// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! Main.qml that doesn't load (TASK-1137): a damaged or half-finished
//! install. OST logs the file and Qt's errors, gives up the single-instance
//! socket, tells the desktop and quits with [`STATUS`]. Before, it ran on
//! with no window and took every later launch.
//!
//! src/native.cpp's ost_quit_on_load_failure sees the failure and ends the
//! event loop; `main` does the rest right after it.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use teams_cli::i18n::{fill, tr};

use crate::notify_bus::{Toast, show_now};

/// The exit status of a run whose top-level QML didn't load
/// (native.cpp's ost_quit_on_load_failure and HarnessTimers.qml's loadModes
/// quit with it).
pub const STATUS: i32 = 7;

/// How long the way out waits for the notification server: long enough for
/// one the session bus starts first (OST started with the session), short
/// enough that a launch waiting for this one's instance lock (`main`'s
/// HANDOVER_WAIT, 5 s) still gets it.
const NOTICE_LIMIT: Duration = Duration::from_secs(3);

static HAPPENED: AtomicBool = AtomicBool::new(false);

/// Whether this run's top-level QML file didn't load.
pub fn happened() -> bool {
    HAPPENED.load(Ordering::SeqCst)
}

/// The top-level QML file `url` didn't load, with Qt's `errors`: logged here,
/// as Qt prints them to stderr only.
///
/// # Safety
/// `url` and `errors` are NUL-terminated, alive for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ost_load_failed(
    url: *const core::ffi::c_char,
    errors: *const core::ffi::c_char,
) {
    crate::ffi::guard("ost_load_failed", (), || {
        HAPPENED.store(true, Ordering::SeqCst);
        if url.is_null() || errors.is_null() {
            return;
        }
        // SAFETY: the caller's contract, and neither is null.
        let (url, errors) = unsafe {
            (
                std::ffi::CStr::from_ptr(url).to_string_lossy(),
                std::ffi::CStr::from_ptr(errors).to_string_lossy(),
            )
        };
        tracing::error!("{url} didn't load; quitting. Qt's errors: {errors}");
    })
}

/// [`crate::release_instance_socket`] for good, before the process is done:
/// this one has nothing to show a launch. The socket another start makes from
/// now on is that start's, never removed at this one's end. Launches already
/// handed over are lost with it; how many is logged.
pub fn give_up_instance_socket() {
    crate::release_instance_socket();
    crate::OWNS_INSTANCE_SOCKET.store(false, Ordering::Release);
    let lost = crate::early_lines().lines.len();
    if lost > 0 {
        tracing::warn!("{lost} launch(es) handed over while OST started are lost with it");
    }
}

/// What the desktop shows: that the install is damaged, and where the log is
/// (when there is one). It stays until it's dismissed: OST may have started
/// with the session, with nobody looking.
fn notice(log: Option<&Path>) -> Toast {
    let mut body =
        tr("OST could not start: part of its installation is missing or damaged. Reinstall OST.");
    if let Some(log) = log {
        body.push('\n');
        body.push_str(&fill(&tr("Log: %1"), &[&log.to_string_lossy()]));
    }
    let mut toast = Toast::new("OST", body);
    toast.timeout_ms = 0;
    toast
}

/// Tell the desktop, waiting for its answer at most [`NOTICE_LIMIT`].
pub fn tell(log: &Path) {
    let shown = show_now(notice(log.exists().then_some(log)), NOTICE_LIMIT);
    tracing::info!(
        shown = shown.is_some(),
        "told the desktop that OST could not start"
    );
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_notice_says_what_to_do_and_where_the_log_is() {
        let said =
            "OST could not start: part of its installation is missing or damaged. Reinstall OST.";
        let toast = notice(Some(Path::new("/state/ost/ost-desktop.log")));
        assert_eq!(toast.summary, "OST");
        assert_eq!(
            toast.body,
            format!("{said}\nLog: /state/ost/ost-desktop.log")
        );
        // It stays until dismissed, and has no button that would need OST.
        assert_eq!(toast.timeout_ms, 0);
        assert!(toast.actions.is_empty());
        // No log file (its folder can't be written): nothing to point at.
        assert_eq!(notice(None).body, said);
    }
}
