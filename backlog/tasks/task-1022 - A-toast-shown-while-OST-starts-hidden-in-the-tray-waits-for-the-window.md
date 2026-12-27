---
id: TASK-1022
title: A toast shown while OST starts hidden in the tray waits for the window
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-23T06:56:00Z'
updated_date: '2026-12-27T14:56:00Z'
labels:
  - compose
  - notifications
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When OST starts hidden in the tray (Start with the computer, or a restart), a toast it shows at start (for example where documents or a recording were moved) runs its time while no window is visible, so it is gone before anyone opens the window and the message is never read. Its time should only run while the window is visible.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A toast shown while OST starts hidden in the tray starts its time only once the window is first shown
- [x] #2 Toasts shown while the window is visible keep their current durations
- [x] #3 A QML test fails if a hidden window's toast times out before the window is shown, with its red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-24 (shell agent, taken over from compose): branch task-1022-toast-hidden, the in-app toast's timer is ToastTimer.qml: its time runs only while the main window is shown (visible, not minimized or hidden); begin(ms) while hidden keeps the toast pending with its whole time and starts it when the window is shown. Main.qml's showToast uses it; durations unchanged (5 s, errors 2 s, or the toast's own).
- tst_toast_timer.qml: hidden 400 ms then shown, the 100 ms toast fires only after being shown, its whole time after; shown, it runs at once. Red drill: begin() ignoring the window, the hidden test fails ("no time ran while the window was hidden").

- Review (coordinator): the wait now applies only until the main window is first shown in this run (ToastTimer.everShown, set at creation when shown and on the first showing); after that a toast raised while the window is hidden runs its time at once, so nobody opens the window to an hours-old notice.
- tst_toast_timer.qml: 5 passed. Red drills: begin() ignoring everShown fails test_once_shown_a_hidden_windows_toast_runs_at_once ("hidden again later, its time runs"); begin() never waiting fails the hidden-at-start test.

2026-12-26 (finisher): branch task-1022-toast-hidden-r1, rebased onto main 07b85002e without conflicts.
- #3: tst_toast_timer.qml 5 passed; two drills run again on the rebased branch, each red at its predicted assert (begin() never waiting; begin() ignoring everShown).
- clippy on GitHub green (run 52018907866); qmllint: no category higher than on main (this machine's).
- All 172 QML test files on GitHub (Qt 6.10.2) passed (run 52022686446), on a test tree with this and three other finished branches merged.
- The Rust tests on GitHub: 6098 passed, none failed (run 52023746361), on the same merged test tree; several of them read Main.qml as text.
- #1 and #2 stay open for a look in the real window: the tests cover ToastTimer.qml; Main.qml's lines that hand it the window's state are read, not tested. To check: OST started hidden in the tray and started minimized, a toast raised meanwhile, then the window shown; and one toast with the window visible, still 5 s.

- Built so far (#1088): the toast's time waits until the window is first shown (tray start). #1 and #2 stay open for the look in the real window, below.
- 2026-12-27, #1 reworded (coordinator): the minimized start is out of it. OST has no setting to start minimized. A window manager that minimizes OST does so after the window has counted as shown, so the toast's time runs (tried with ToastTimer in a window minimized right after its creation, offscreen: the toast ran out unseen). On Wayland an app can't know: xdg-shell's set_minimized says "There is no way to know if the surface is currently minimized". The changelog and ToastTimer.qml's comment no longer promise it.
- Live look, no account and no Teams needed. The steps are put together from the code and haven't been run. The toast is the one every start makes of a kept sign-out notice (backend_qobject.rs, "ost-cleanup"); it lasts 15 s (FOLDER_TOAST_MS), so times are for 15 s, not 5 s. The window shows itself 15 s after a hidden start when nobody is signed in (Main.qml, startHidden).
  0. A build of this branch (release or test harness), and once a build of main without it, for the comparison. A sandbox: `tools/testinfra/compositor-sandbox/sandbox.sh start sway --id t1022 --out 1400x900@0,0`. An own work folder W with W/config/ost, W/state/ost, W/cache, W/data, each 0700.
     W/config/ost/desktop.json: {"openInBackground":"true"}
     W/state/ost/sign-out-notices.json (0600): [{"Moved":"/tmp/toast-1022"}]
     OST deletes the notice as it reads it: write it again before every start.
  A. Hidden in the tray: note the time and run `sandbox.sh run t1022 --log W/a.log -- env XDG_CONFIG_HOME=W/config XDG_STATE_HOME=W/state XDG_CACHE_HOME=W/cache XDG_DATA_HOME=W/data OST_NO_KEYRING=1 <ost-desktop> --autostart` (W as a full path; the two XDG folders go after `--`, since sandbox.sh finds its own sandbox by XDG_STATE_HOME).
     At 10 s: `sandbox.sh windows t1022` lists no OST window, and the notice file is gone (the toast has been raised). If the file is still there, the run says nothing.
     At 22 s: `sandbox.sh shot t1022 W/a22.png`: the window is there, and at its bottom left the toast "Documents you edited after opening them in their app were moved to /tmp/toast-1022." That is #1. Main's build has lost it by then (raised in the first seconds, gone about 17 s after the start).
     At 35 s: another shot, the toast is gone (its 15 s ran from the showing).
  B. Window visible: end A's OST by its recorded pid, write the notice again, start the same way without `--autostart`. Shot at 8 s: the toast is there. Shot at 22 s: gone. That is #2 for a toast with its own time; the usual 5 s and an error's 2 s go through the same call and aren't seen here.
  C. End OST by its pid, `sandbox.sh stop t1022`, remove W.
  If the start is slow (the window later than about 3 s after the start in B), move every time by as much.

Live look, 2026-12-27 09:32-09:34 UTC on linuxlt (the steps above, in a headless sway of its own, no account; in every start the notice file was gone 1.0 s after the start, so the toast had been raised):
- #1, hidden in the tray (main 70a4378c9 merged with #1088's head): at 10 s OST had no window; the window came at 16.5 s; the toast "Documents you edited after opening them in their app were moved to /tmp/toast-1022." is there at 22 s and gone at 35 s.
- The comparison, a build of main without #1088, started the same way: the window at 16.5 s, and at 22 s no toast.
- #2, started with its window visible (the build with #1088): the window at 1.6 s, the toast there at 8 s and gone at 22 s, as its 15 s say. The usual 5 s and an error's 2 s go through the same call and weren't looked at here.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A toast raised while OST starts hidden in the tray now waits: its time starts when the window is first shown, so its message can be read (#1088). Toasts raised later, or with the window visible, keep their times. A QML test with red drills covers the timer; the start from the tray and the visible start were looked at live on linuxlt.
<!-- SECTION:FINAL_SUMMARY:END -->
