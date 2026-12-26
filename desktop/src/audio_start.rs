// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! OST's start never stays stuck in Qt's first audio device list (TASK-1202).
//!
//! Qt Multimedia makes its audio devices once per process, on first use
//! (`std::call_once` in QPlatformMediaIntegration::audioDevices), and every
//! later use waits for that. Its PipeWire backend's first device list
//! (QAudioDeviceMonitor::getDeviceLists, Qt 6.10 to 6.12) loops with no limit
//! until every device record's format is known; a record whose sync is lost
//! keeps it there for good (s1138b: one core, no window, no SIGTERM). The race
//! is rare, so starting again usually gets past it.
//!
//! `main` makes that list first, on the GUI thread, before the backend and
//! the window's load, and a thread of its own times it. Not back within
//! [`STALL_LIMIT`]: the first attempt starts OST again (exec, the same
//! arguments, nothing of the backend has run yet); the second doesn't, but
//! tells the desktop once that OST waits for the sound service, and OST goes
//! on by itself when it answers. A quit signal stops both.

use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// How long the first device list may take: the slowest good starts measured
/// took 0.2-0.8 s, those that rode out a 4 s stop of the sound server 4.4 s,
/// and Qt's own wait for a sync is 3 s (TASK-1202, linuxlt).
pub const STALL_LIMIT: Duration = Duration::from_secs(8);
/// The attempt a restart is, in the environment of the OST it execs (taken
/// out again first thing, so nothing OST starts later inherits it).
pub const MARKER: &str = "OST_AUDIO_START_ATTEMPT";
/// The last attempt: it waits instead of starting OST again.
pub const LAST_ATTEMPT: u32 = 2;
/// The lines other launches handed over before the restart (`main.rs`'s
/// instance socket: "activate", "open", "link"), one per line, in the
/// environment of the OST the restart execs, taken out again first thing
/// as [`MARKER`] is. Not in its arguments: /proc/<pid>/cmdline is readable
/// by other users, and a Teams link can carry a join secret (Codex on
/// #1070).
pub const HANDED_OVER: &str = "OST_AUDIO_START_HANDED_OVER";
/// The most [`HANDED_OVER`] carries: later lines past it are dropped.
pub const HANDED_OVER_MAX: usize = 32 * 1024;
/// Variables a start reads once and Qt then unsets (Wayland's and X11's
/// activation tokens): kept for the restart, which still has to show the
/// window.
const TOKENS: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

/// The restart's answer when a quit signal came while it got ready (the
/// instance socket's drain takes up to a few seconds): it didn't exec, and
/// OST is ending, not failing to start again (Codex on #1070).
#[derive(Debug)]
struct QuitRequested;

impl std::fmt::Display for QuitRequested {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("quit requested")
    }
}

impl std::error::Error for QuitRequested {}

/// The error a restart returns when it didn't exec because OST is quitting.
pub fn quit_requested() -> std::io::Error {
    std::io::Error::other(QuitRequested)
}

/// Whether `err` is [`quit_requested`]'s.
pub fn is_quit_requested(err: &std::io::Error) -> bool {
    err.get_ref().is_some_and(|e| e.is::<QuitRequested>())
}

/// What the guard does when the list isn't back in time.
#[derive(Debug, PartialEq, Eq)]
pub enum Stalled {
    /// Start OST again, as this attempt.
    Restart(u32),
    /// Wait, telling the desktop once.
    Wait,
    /// Nothing: OST is quitting.
    Quit,
}

/// [`Stalled`] for `attempt`, `quitting` when a quit signal came.
pub fn on_stall(attempt: u32, quitting: bool) -> Stalled {
    if quitting {
        Stalled::Quit
    } else if attempt < LAST_ATTEMPT {
        Stalled::Restart(attempt + 1)
    } else {
        Stalled::Wait
    }
}

/// The attempt a marker value says: 1 without one; one that's there but
/// isn't an attempt we know counts as the last, so a start marked by
/// mistake never starts again (read as the first, a restart that marks it
/// wrong would start again and again, with no window ever).
pub fn attempt_of(marker: Option<&std::ffi::OsStr>) -> u32 {
    let Some(marker) = marker else {
        return 1;
    };
    marker
        .to_str()
        .and_then(|m| m.parse::<u32>().ok())
        .filter(|a| (1..=LAST_ATTEMPT).contains(a))
        .unwrap_or(LAST_ATTEMPT)
}

/// What `main` keeps from its first lines for a restart.
pub struct Start {
    pub attempt: u32,
    /// The activation tokens the start came with.
    tokens: Vec<(&'static str, std::ffi::OsString)>,
    /// What other launches handed the attempt before this one over before
    /// its restart ([`HANDED_OVER`]), oldest first.
    pub handed_over: Vec<String>,
    /// The descriptors open as `main` began (test harness only: a restart
    /// must bring none of the earlier run's).
    #[cfg(feature = "test-harness")]
    pub fds: Vec<String>,
}

/// First thing in `main`, before any thread: the attempt (its marker taken
/// out of the environment) and the activation tokens.
pub fn take() -> Start {
    let attempt = attempt_of(std::env::var_os(MARKER).as_deref());
    // SAFETY: called in `main` before any other thread exists to read the
    // environment (as use_no_depth_buffer).
    unsafe { std::env::remove_var(MARKER) };
    let handed_over = handed_over_lines(std::env::var_os(HANDED_OVER).as_deref());
    // SAFETY: as above.
    unsafe { std::env::remove_var(HANDED_OVER) };
    let tokens = TOKENS
        .iter()
        .filter_map(|k| std::env::var_os(k).map(|v| (*k, v)))
        .collect();
    #[cfg(feature = "test-harness")]
    let fds = std::fs::read_dir("/proc/self/fd")
        .map(|d| {
            let mut v: Vec<String> = d
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            v.sort_by_key(|f| f.parse::<u32>().unwrap_or(u32::MAX));
            v
        })
        .unwrap_or_default();
    Start {
        attempt,
        tokens,
        handed_over,
        #[cfg(feature = "test-harness")]
        fds,
    }
}

impl Start {
    /// A start as `attempt`, with no tokens or lines (tests).
    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub fn for_tests(attempt: u32) -> Start {
        Start {
            attempt,
            tokens: Vec::new(),
            handed_over: Vec::new(),
            #[cfg(feature = "test-harness")]
            fds: Vec::new(),
        }
    }

    /// `cmd` as the restart after this attempt: the marker and the tokens.
    pub fn restart(&self, mut cmd: std::process::Command) -> std::process::Command {
        cmd.env(MARKER, (self.attempt + 1).to_string());
        for (k, v) in &self.tokens {
            cmd.env(k, v);
        }
        cmd
    }
}

/// `cmd` with the lines other launches handed over ([`HANDED_OVER`]), as
/// many whole lines as fit in [`HANDED_OVER_MAX`]; none: unchanged.
pub fn with_handed_over(mut cmd: std::process::Command, lines: &[String]) -> std::process::Command {
    if let Some(v) = handed_over_value(lines) {
        let sent = v.matches('\n').count();
        let all = lines
            .iter()
            .filter(|l| {
                let l = l.trim_end_matches(['\n', '\r']);
                !l.is_empty() && !l.contains('\0')
            })
            .count();
        if sent < all {
            tracing::warn!(
                "audio start: {} of {all} launch line(s) past {HANDED_OVER_MAX} bytes: not passed to the restart",
                all - sent
            );
        }
        cmd.env(HANDED_OVER, v);
    }
    cmd
}

/// [`HANDED_OVER`]'s value for `lines`: each one ending in a newline, whole
/// lines only, up to [`HANDED_OVER_MAX`]; None for none.
pub fn handed_over_value(lines: &[String]) -> Option<String> {
    let mut v = String::new();
    for l in lines {
        let l = l.trim_end_matches(['\n', '\r']);
        if l.is_empty() || l.contains('\0') {
            continue;
        }
        if v.len() + l.len() + 1 > HANDED_OVER_MAX {
            break;
        }
        v.push_str(l);
        v.push('\n');
    }
    (!v.is_empty()).then_some(v)
}

/// The lines in a [`HANDED_OVER`] value, each with its newline (as the
/// instance socket reads them); none for none, a value that isn't UTF-8 or
/// is longer than [`HANDED_OVER_MAX`].
pub fn handed_over_lines(value: Option<&std::ffi::OsStr>) -> Vec<String> {
    let Some(v) = value.and_then(|v| v.to_str()) else {
        return Vec::new();
    };
    if v.len() > HANDED_OVER_MAX {
        return Vec::new();
    }
    v.split_inclusive('\n')
        .filter(|l| l.ends_with('\n') && l.len() > 1)
        .map(str::to_string)
        .collect()
}

/// The guard's state: whether the list is back.
struct Done {
    back: Mutex<bool>,
    cv: Condvar,
}

/// Make Qt's audio devices with `make` on this (the GUI) thread, timed by a
/// thread of its own: at [`STALL_LIMIT`] it acts as [`on_stall`] says for
/// `attempt` (`quitting` read then). `restart` execs OST again and returns
/// only when that failed; `notice` tells the desktop and returns what
/// `withdraw` takes away once the list is back. Returns what `make` did.
pub fn first_devices<N: Send + 'static>(
    attempt: u32,
    make: impl FnOnce() -> i32,
    quitting: impl Fn() -> bool + Send + 'static,
    restart: impl FnOnce() -> std::io::Error + Send + 'static,
    notice: impl FnOnce() -> Option<N> + Send + 'static,
    withdraw: impl FnOnce(N) + Send + 'static,
) -> i32 {
    first_devices_within(
        STALL_LIMIT,
        attempt,
        make,
        quitting,
        restart,
        notice,
        withdraw,
    )
}

/// [`first_devices`] with the limit given (tests).
pub fn first_devices_within<N: Send + 'static>(
    limit: Duration,
    attempt: u32,
    make: impl FnOnce() -> i32,
    quitting: impl Fn() -> bool + Send + 'static,
    restart: impl FnOnce() -> std::io::Error + Send + 'static,
    notice: impl FnOnce() -> Option<N> + Send + 'static,
    withdraw: impl FnOnce(N) + Send + 'static,
) -> i32 {
    let done = std::sync::Arc::new(Done {
        back: Mutex::new(false),
        cv: Condvar::new(),
    });
    let watch = done.clone();
    let guard = std::thread::Builder::new()
        .name("ost-audio-start".into())
        .spawn(move || {
            let back = watch.back.lock().unwrap_or_else(|e| e.into_inner());
            let (back, _) = watch
                .cv
                .wait_timeout_while(back, limit, |b| !*b)
                .unwrap_or_else(|e| e.into_inner());
            if *back {
                return;
            }
            match on_stall(attempt, quitting()) {
                Stalled::Quit => {
                    tracing::warn!("audio start: Qt's audio device list not back after {} s (attempt {attempt}); quitting, so not starting again", limit.as_secs());
                }
                Stalled::Restart(next) => {
                    tracing::warn!("audio start: Qt's audio device list not back after {} s (attempt {attempt}; its PipeWire backend can wait for good, TASK-1202): starting OST again (attempt {next})", limit.as_secs());
                    // The lock held through the exec: the list coming back
                    // meanwhile waits, and the exec replaces it all.
                    let err = restart();
                    if is_quit_requested(&err) {
                        // A quit signal came while the restart got ready:
                        // OST is ending (the stuck-quit guard ends it if the
                        // main thread stays in the list), nothing to tell.
                        tracing::warn!("audio start: a quit signal came before starting again; quitting, so not starting again");
                        return;
                    }
                    tracing::warn!("audio start: starting again failed ({err}); waiting");
                    drop(back);
                    wait_telling(&watch, notice, withdraw);
                }
                Stalled::Wait => {
                    tracing::warn!("audio start: Qt's audio device list not back after {} s (attempt {attempt}): waiting for the sound service", limit.as_secs());
                    drop(back);
                    wait_telling(&watch, notice, withdraw);
                }
            }
        });
    let t0 = Instant::now();
    let n = make();
    {
        let mut back = done.back.lock().unwrap_or_else(|e| e.into_inner());
        *back = true;
        done.cv.notify_all();
    }
    tracing::info!(
        "audio start: Qt's audio devices ready in {} ms (attempt {attempt}, {n} speakers)",
        t0.elapsed().as_millis()
    );
    if guard.is_err() {
        tracing::warn!("audio start: no guard thread; the list was made untimed");
    }
    n
}

/// The desktop told once; that notice withdrawn when the list is back.
fn wait_telling<N>(done: &Done, notice: impl FnOnce() -> Option<N>, withdraw: impl FnOnce(N)) {
    let shown = notice();
    tracing::info!(
        shown = shown.is_some(),
        "audio start: told the desktop OST waits for the sound service"
    );
    let back = done.back.lock().unwrap_or_else(|e| e.into_inner());
    drop(
        done.cv
            .wait_while(back, |b| !*b)
            .unwrap_or_else(|e| e.into_inner()),
    );
    if let Some(n) = shown {
        withdraw(n);
        tracing::info!("audio start: the notice withdrawn, the list is back");
    }
}

/// The notice's words (TASK-1202).
pub const NOTICE_SUMMARY: &str = "OST";
pub const NOTICE_BODY: &str = "OST is waiting for your computer's sound service, which isn't answering. OST opens as soon as it does.";

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn the_first_attempt_starts_again_the_second_waits_a_quit_does_neither() {
        assert_eq!(on_stall(1, false), Stalled::Restart(2));
        assert_eq!(on_stall(2, false), Stalled::Wait);
        assert_eq!(on_stall(3, false), Stalled::Wait);
        assert_eq!(on_stall(1, true), Stalled::Quit);
        assert_eq!(on_stall(2, true), Stalled::Quit);
    }

    #[test]
    fn the_marker_says_the_attempt() {
        use std::ffi::OsStr;
        assert_eq!(attempt_of(None), 1);
        assert_eq!(attempt_of(Some(OsStr::new("2"))), 2);
        assert_eq!(attempt_of(Some(OsStr::new("1"))), 1);
        // One there that isn't an attempt we know: the last, never
        // another restart.
        for odd in ["", "0", "3", "x", "-1"] {
            assert_eq!(attempt_of(Some(OsStr::new(odd))), LAST_ATTEMPT, "{odd:?}");
        }
        use std::os::unix::ffi::OsStrExt;
        let not_utf8 = OsStr::from_bytes(b"2\xff");
        assert_eq!(attempt_of(Some(not_utf8)), LAST_ATTEMPT);
        assert_eq!(
            on_stall(attempt_of(Some(OsStr::new("3"))), false),
            Stalled::Wait
        );
    }

    #[test]
    fn a_restart_carries_the_next_attempt_and_the_tokens() {
        let start = Start {
            attempt: 1,
            tokens: vec![("XDG_ACTIVATION_TOKEN", "tok".into())],
            handed_over: vec![],
            #[cfg(feature = "test-harness")]
            fds: vec![],
        };
        let cmd = start.restart(std::process::Command::new("/bin/true"));
        let envs: Vec<_> = cmd.get_envs().collect();
        assert!(envs.contains(&(
            std::ffi::OsStr::new(MARKER),
            Some(std::ffi::OsStr::new("2"))
        )));
        assert!(envs.contains(&(
            std::ffi::OsStr::new("XDG_ACTIVATION_TOKEN"),
            Some(std::ffi::OsStr::new("tok"))
        )));
    }

    /// The lines handed over go whole, in order, each with its newline,
    /// up to the limit; back out of the variable the same; nothing that
    /// isn't a line, or too long a value, comes back.
    #[test]
    fn handed_over_lines_go_whole_and_come_back_the_same() {
        use std::ffi::OsStr;
        let lines = vec![
            "link\thttps://teams.microsoft.com/l/meetup-join/x\n".to_string(),
            "activate\n".to_string(),
            "\n".to_string(),
            "open\t19:abc@thread.v2\tA chat".to_string(),
        ];
        let v = handed_over_value(&lines).unwrap();
        assert_eq!(
            v,
            "link\thttps://teams.microsoft.com/l/meetup-join/x\nactivate\nopen\t19:abc@thread.v2\tA chat\n"
        );
        assert_eq!(
            handed_over_lines(Some(OsStr::new(&v))),
            vec![
                "link\thttps://teams.microsoft.com/l/meetup-join/x\n",
                "activate\n",
                "open\t19:abc@thread.v2\tA chat\n"
            ]
        );
        assert_eq!(handed_over_value(&[]), None);
        assert!(handed_over_lines(None).is_empty());
        // A part without its newline (cut) isn't a line.
        assert_eq!(
            handed_over_lines(Some(OsStr::new("activate\nlink\tx"))),
            vec!["activate\n"]
        );
        // Whole lines only, up to the limit.
        let long = format!("link\t{}\n", "x".repeat(HANDED_OVER_MAX / 2));
        let v = handed_over_value(&[long.clone(), long.clone(), "activate".into()]).unwrap();
        assert_eq!(v, long);
        let too_long = "activate\n".repeat(HANDED_OVER_MAX / 9 + 1);
        assert!(handed_over_lines(Some(OsStr::new(&too_long))).is_empty());
        use std::os::unix::ffi::OsStrExt;
        assert!(handed_over_lines(Some(OsStr::from_bytes(b"activate\n\xff\n"))).is_empty());
        let cmd = with_handed_over(
            std::process::Command::new("/bin/true"),
            &["activate\n".into()],
        );
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == OsStr::new(HANDED_OVER) && v == Some(OsStr::new("activate\n")))
        );
        let cmd = with_handed_over(std::process::Command::new("/bin/true"), &[]);
        assert_eq!(cmd.get_envs().count(), 0);
    }

    /// Counters for one run of [`first_devices_within`].
    #[derive(Default)]
    struct Seen {
        restarts: AtomicU32,
        notices: AtomicU32,
        withdrawn: AtomicU32,
    }

    fn run(attempt: u32, takes: Duration, quitting: bool) -> Arc<Seen> {
        run_with(attempt, takes, quitting, || {
            std::io::Error::other("no exec in a test")
        })
    }

    fn run_with(
        attempt: u32,
        takes: Duration,
        quitting: bool,
        answer: impl FnOnce() -> std::io::Error + Send + 'static,
    ) -> Arc<Seen> {
        let seen = Arc::new(Seen::default());
        let (r, n, w) = (seen.clone(), seen.clone(), seen.clone());
        let got = first_devices_within(
            Duration::from_millis(100),
            attempt,
            || {
                std::thread::sleep(takes);
                3
            },
            move || quitting,
            move || {
                r.restarts.fetch_add(1, Ordering::SeqCst);
                answer()
            },
            move || {
                n.notices.fetch_add(1, Ordering::SeqCst);
                Some(7u32)
            },
            move |id| {
                assert_eq!(id, 7);
                w.withdrawn.fetch_add(1, Ordering::SeqCst);
            },
        );
        assert_eq!(got, 3);
        // (The guard finishes withdrawing after the list is back.)
        std::thread::sleep(Duration::from_millis(100));
        seen
    }

    #[test]
    fn a_quick_list_wakes_nobody() {
        let s = run(1, Duration::from_millis(5), false);
        assert_eq!(s.restarts.load(Ordering::SeqCst), 0);
        assert_eq!(s.notices.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_stuck_first_attempt_starts_again_once() {
        let s = run(1, Duration::from_millis(400), false);
        assert_eq!(s.restarts.load(Ordering::SeqCst), 1);
        // (A restart that failed falls back to waiting, telling once.)
        assert_eq!(s.notices.load(Ordering::SeqCst), 1);
        assert_eq!(s.withdrawn.load(Ordering::SeqCst), 1);
    }

    /// A quit signal while the restart got ready: no exec, and no waiting
    /// or telling the desktop either: OST is ending.
    #[test]
    fn a_restart_that_sees_a_quit_tells_nobody() {
        let s = run_with(1, Duration::from_millis(400), false, quit_requested);
        assert_eq!(s.restarts.load(Ordering::SeqCst), 1);
        assert_eq!(s.notices.load(Ordering::SeqCst), 0);
        assert_eq!(s.withdrawn.load(Ordering::SeqCst), 0);
        assert!(is_quit_requested(&quit_requested()));
        assert!(!is_quit_requested(&std::io::Error::other("no exec")));
        assert!(!is_quit_requested(&std::io::Error::from(
            std::io::ErrorKind::NotFound
        )));
    }

    #[test]
    fn a_stuck_second_attempt_tells_once_and_withdraws_it() {
        let s = run(2, Duration::from_millis(400), false);
        assert_eq!(s.restarts.load(Ordering::SeqCst), 0);
        assert_eq!(s.notices.load(Ordering::SeqCst), 1);
        assert_eq!(s.withdrawn.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn quitting_neither_starts_again_nor_tells() {
        let s = run(1, Duration::from_millis(400), true);
        assert_eq!(s.restarts.load(Ordering::SeqCst), 0);
        assert_eq!(s.notices.load(Ordering::SeqCst), 0);
    }
}
