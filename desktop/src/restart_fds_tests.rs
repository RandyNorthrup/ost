// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! Tests of restart_fds.rs: what a restart keeps open, and which processes it collects.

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

const STEP: &str = "OST_RESTART_FDS_TEST_STEP";

/// This test binary again, running only `test`, as its step `step`.
fn again(test: &str, step: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", test, "--test-threads=1", "--nocapture"])
        .env(STEP, step);
    cmd
}

/// The whole chain in processes of its own, by exec as in a real
/// restart: a launcher that leaves a pipe open in OST (the AppImage's
/// runtime), the first run, which opens three more, and its restart.
#[test]
fn a_restart_keeps_what_ost_was_started_with_and_no_more() {
    const NAME: &str = "restart_fds::tests::a_restart_keeps_what_ost_was_started_with_and_no_more";
    match std::env::var(STEP).as_deref() {
        Ok("launcher") => {
            eprintln!("launcher left {}", what(passed_on()));
            panic!("not started: {}", again(NAME, "first").exec());
        }
        Ok("first") => {
            note();
            for _ in 0..3 {
                eprintln!("first opened {}", what(passed_on()));
            }
            // A restart that fails leaves this run as it was.
            let missing = std::process::Command::new("/nonexistent/ost-desktop");
            assert_eq!(exec(missing).kind(), std::io::ErrorKind::NotFound);
            panic!("not restarted: {}", exec(again(NAME, "restart")));
        }
        Ok("restart") => {
            for fd in open_now().unwrap() {
                eprintln!("restart has {}", what(fd));
            }
        }
        _ => {
            let out = again(NAME, "launcher").output().unwrap();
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

/// A first run with a program that runs on and, after it, two child
/// processes that end a second later restarts: the restart collects the
/// two without waiting for the first, and leaves one it started itself,
/// which has ended before them, to whoever asks for it.
#[test]
fn a_restart_collects_the_first_runs_ended_processes() {
    const NAME: &str = "restart_fds::tests::a_restart_collects_the_first_runs_ended_processes";
    let sleep = |secs: &str| {
        std::process::Command::new("sleep")
            .arg(secs)
            .spawn()
            .unwrap()
    };
    // Whether all of `pids` are gone within 20 s, collected too.
    let gone = |pids: &[libc::pid_t]| {
        (0..1000).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let listed = children_of_any_thread();
            !pids.iter().any(|p| listed.contains(p))
        })
    };
    match std::env::var(STEP).as_deref() {
        Ok("first") => {
            note();
            assert!(children_now().is_empty());
            let _children = (sleep("60"), sleep("1"), sleep("1"));
            panic!("not restarted: {}", exec(again(NAME, "restart")));
        }
        Ok("restart") => {
            note();
            let old = OLD_CHILDREN.get().unwrap();
            assert_eq!(old.len(), 3, "the first run's processes aren't noted");
            let (long, short) = (old[0], &old[1..]);
            let args = std::fs::read(format!("/proc/{long}/cmdline")).unwrap();
            let mut own = sleep("0");
            let state = format!("/proc/{}/stat", own.id());
            while !std::fs::read_to_string(&state).unwrap().contains(") Z ") {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            collect_old_children();
            let collected = gone(short);
            let runs_on = children_of_any_thread().contains(&long);
            let own = own.wait().map_err(|e| e.to_string());
            // (The long one never outlives the test.)
            let killed = std::process::Command::new("kill")
                .arg(long.to_string())
                .status()
                .unwrap();
            assert_eq!(args, b"sleep\x0060\0", "the long one isn't listed first");
            assert!(collected, "the first run's processes are still listed");
            assert!(runs_on && killed.success(), "the long one didn't run on");
            assert!(
                own.as_ref().is_ok_and(|s| s.success()),
                "the process this run started was collected too: {own:?}"
            );
            assert!(gone(&[long]), "the long one, ended, is still listed");
        }
        _ => {
            let out = again(NAME, "first").output().unwrap();
            let (o, e) = (
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr),
            );
            assert!(out.status.success() && o.contains("1 passed"), "{o}{e}");
        }
    }
}

/// The children of all this process's threads (a test runs in one that
/// isn't the first).
fn children_of_any_thread() -> Vec<libc::pid_t> {
    std::fs::read_dir("/proc/self/task")
        .unwrap()
        .flatten()
        .filter_map(|t| std::fs::read_to_string(t.path().join("children")).ok())
        .flat_map(|c| {
            c.split_whitespace()
                .filter_map(|p| p.parse().ok())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Every exec of OST by OST goes through [`exec`].
#[test]
fn main_restarts_only_through_here() {
    let main = include_str!("main.rs");
    assert_eq!(main.matches("restart_fds::exec(").count(), 2);
    assert!(!main.contains("CommandExt"));
    let noted = main.find("restart_fds::note();").unwrap();
    assert!(noted < main.find("qt_env::shield();").unwrap());
    // The waiting thread starts once the environment is done with.
    let collects = main.find("restart_fds::collect_old_children();").unwrap();
    assert!(main.rfind("set_var(").unwrap() < collects);
}
