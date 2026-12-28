// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! A restart starts with the files OST itself was started with, and no more.
//!
//! OST restarts by exec (Save and restart, Sign out, a sign-in that needs a
//! new start, the audio start guard), and exec keeps every open descriptor
//! that isn't marked close-on-exec. Rust marks its own; Qt, Chromium and the
//! graphics drivers leave many unmarked. Each restart passed those on:
//! sockets, pipes and shared memory nothing used any more, and with them the
//! first run's ends of its connections to Chromium's processes.
//!
//! What OST was started with has to stay open, though: the AppImage's runtime
//! leaves the read end of a pipe in the program it starts and unmounts the
//! image, OST's own files, once nobody holds it any more. So `main` notes
//! first thing what is open ([`note`]), and [`exec`] marks all the rest.

use std::os::fd::RawFd;
use std::os::unix::process::CommandExt;
use std::sync::OnceLock;

/// The descriptors this OST was started with; None when they couldn't be
/// read (then a restart passes everything on, as exec does by itself).
static STARTED_WITH: OnceLock<Option<Vec<RawFd>>> = OnceLock::new();

/// First thing in `main`, before OST opens anything.
pub fn note() {
    let _ = STARTED_WITH.set(open_now());
}

/// Replace this process by `cmd`, which gets stdin, stdout, stderr and what
/// OST itself was started with ([`note`]). Returns only when that failed;
/// the marks then stay, and change nothing for this run or for the programs
/// it starts, which get the descriptors meant for them by dup.
pub fn exec(mut cmd: std::process::Command) -> std::io::Error {
    close_the_rest_on_exec();
    cmd.exec()
}

/// Mark every open descriptor but stdin, stdout, stderr and what OST was
/// started with close-on-exec.
fn close_the_rest_on_exec() {
    let (Some(Some(started_with)), Some(open)) = (STARTED_WITH.get(), open_now()) else {
        tracing::warn!("restart: the open files couldn't be read; all of them stay open in it");
        return;
    };
    let unmarked: Vec<RawFd> = open
        .into_iter()
        .filter(|fd| *fd > libc::STDERR_FILENO && !started_with.contains(fd))
        .filter(|fd| flags(*fd).is_some_and(|f| f & libc::FD_CLOEXEC == 0))
        .collect();
    let closed = unmarked
        .iter()
        .filter(|fd| set_flags(**fd, libc::FD_CLOEXEC))
        .count();
    tracing::info!(
        "restart: {closed} of {} file(s) this run left open for it close with this run",
        unmarked.len()
    );
}

/// The descriptors open now, but for the listing's own.
fn open_now() -> Option<Vec<RawFd>> {
    let listed: Vec<RawFd> = std::fs::read_dir("/proc/self/fd")
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .collect();
    // (The listing had a descriptor too; it is closed by now.)
    Some(
        listed
            .into_iter()
            .filter(|fd| flags(*fd).is_some())
            .collect(),
    )
}

/// `fd`'s descriptor flags; None when it isn't open.
fn flags(fd: RawFd) -> Option<libc::c_int> {
    // SAFETY: F_GETFD takes no third argument, touches no memory of ours and
    // answers EBADF for a descriptor that isn't open.
    let f = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    (f >= 0).then_some(f)
}

/// Set `fd`'s descriptor flags; whether that worked.
fn set_flags(fd: RawFd, flags: libc::c_int) -> bool {
    // SAFETY: F_SETFD takes an integer and touches no memory of ours. It
    // closes nothing in this process, so whoever owns `fd` keeps it.
    unsafe { libc::fcntl(fd, libc::F_SETFD, flags) == 0 }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::os::fd::IntoRawFd;

    /// What `fd` is, e.g. "pipe:[4711]": the same text in two runs is the
    /// same pipe.
    fn what(fd: RawFd) -> String {
        std::fs::read_link(format!("/proc/self/fd/{fd}"))
            .map(|t| t.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// A pipe's read end that exec passes on, open until the process ends.
    fn passed_on() -> RawFd {
        let fd = std::io::pipe().unwrap().0.into_raw_fd();
        assert!(set_flags(fd, 0));
        fd
    }

    /// The whole chain in processes of its own, by exec as in a real
    /// restart: a launcher that leaves a pipe open in OST (the AppImage's
    /// runtime), the first run, which opens three more, and its restart.
    #[test]
    fn a_restart_keeps_what_ost_was_started_with_and_no_more() {
        const STEP: &str = "OST_RESTART_FDS_TEST_STEP";
        const NAME: &str =
            "restart_fds::tests::a_restart_keeps_what_ost_was_started_with_and_no_more";
        let run = |step: &str| {
            let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
            cmd.args(["--exact", NAME, "--test-threads=1", "--nocapture"])
                .env(STEP, step);
            cmd
        };
        match std::env::var(STEP).as_deref() {
            Ok("launcher") => {
                eprintln!("launcher left {}", what(passed_on()));
                panic!("not started: {}", run("first").exec());
            }
            Ok("first") => {
                note();
                for _ in 0..3 {
                    eprintln!("first opened {}", what(passed_on()));
                }
                // A restart that fails leaves this run as it was.
                let missing = std::process::Command::new("/nonexistent/ost-desktop");
                assert_eq!(exec(missing).kind(), std::io::ErrorKind::NotFound);
                panic!("not restarted: {}", exec(run("restart")));
            }
            Ok("restart") => {
                for fd in open_now().unwrap() {
                    eprintln!("restart has {}", what(fd));
                }
            }
            _ => {
                let out = run("launcher").output().unwrap();
                let err = String::from_utf8_lossy(&out.stderr);
                assert!(out.status.success(), "{err}");
                let of = |who: &str| -> Vec<String> {
                    err.lines()
                        .filter_map(|l| l.strip_prefix(who))
                        .map(str::to_string)
                        .collect()
                };
                let (left, opened) = (of("launcher left "), of("first opened "));
                let has = of("restart has ");
                assert_eq!((left.len(), opened.len()), (1, 3), "{err}");
                assert!(
                    has.contains(&left[0]),
                    "what OST was started with is closed in its restart: {err}"
                );
                assert!(
                    !opened.iter().any(|o| has.contains(o)),
                    "the first run's files are still open in its restart: {err}"
                );
            }
        }
    }

    /// Every exec of OST by OST goes through [`exec`].
    #[test]
    fn main_restarts_only_through_here() {
        let main = include_str!("main.rs");
        assert_eq!(main.matches("restart_fds::exec(").count(), 2);
        assert!(!main.contains("CommandExt"));
        let noted = main.find("restart_fds::note();").unwrap();
        assert!(noted < main.find("qt_env::shield();").unwrap());
    }
}
