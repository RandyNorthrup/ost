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
//!
//! The first run's child processes stay this process's children over an exec.
//! Chromium's end once their connections are closed, and stay listed as ended
//! until somebody asks for them, which the run that started them can't any
//! more: [`collect_old_children`] does.

use std::os::fd::RawFd;
use std::os::unix::process::CommandExt;
use std::sync::OnceLock;

/// The descriptors this OST was started with; None when they couldn't be
/// read (then a restart passes everything on, as exec does by itself).
static STARTED_WITH: OnceLock<Option<Vec<RawFd>>> = OnceLock::new();

/// The child processes OST began with, which it didn't start in this run.
static OLD_CHILDREN: OnceLock<Vec<libc::pid_t>> = OnceLock::new();

/// First thing in `main`, before OST opens or starts anything.
pub fn note() {
    let _ = STARTED_WITH.set(open_now());
    let _ = OLD_CHILDREN.set(children_now());
}

/// Wait for the child processes OST began with ([`note`]), so none stays
/// listed as ended: each in a thread of its own, as one of them may be a
/// program that runs on for hours. Once `main` is done with the environment:
/// no thread may run while it changes.
pub fn collect_old_children() {
    for &pid in OLD_CHILDREN.get().into_iter().flatten() {
        let waiting = std::thread::Builder::new()
            .name("ost-old-child".into())
            .stack_size(64 * 1024)
            .spawn(move || {
                // SAFETY: a null status is allowed. `pid` is this process's
                // own child from before this run: nothing else waits for it,
                // so its number can't have gone to another process.
                while unsafe { libc::waitpid(pid, std::ptr::null_mut(), 0) } < 0
                    && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
                {
                }
            });
        if let Err(e) = waiting {
            tracing::warn!("restart: no thread to wait for an earlier child process ({e})");
        }
    }
}

/// This process's children; none where the kernel doesn't list them. As
/// `main` begins, its one thread has them all.
fn children_now() -> Vec<libc::pid_t> {
    let pid = std::process::id();
    std::fs::read_to_string(format!("/proc/self/task/{pid}/children"))
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|p| p.parse().ok())
        .collect()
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
#[path = "restart_fds_tests.rs"]
mod tests;
