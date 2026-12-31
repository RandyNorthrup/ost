---
id: TASK-1251
title: >-
  X11 with several monitors: the compact call window opens on the wrong monitor
  or outside all of them
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T02:17:00Z'
updated_date: '2026-12-31T20:30:00Z'
labels:
  - bug
  - desktop
  - calls
  - x11
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while reading TASK-0801. CompactCallWindow.qml places itself at screen.virtualX + screen.desktopAvailableWidth - its width - 6.67, and the same way down. Qt's desktopAvailableWidth and desktopAvailableHeight are the whole desktop's, not the window's monitor's: with 1600x900 at 0,0 and 1920x1080 at 1600,0, both monitors say 3520x1080 (measured with Qt 6.11's offscreen platform and two screens, 2026-12-27).

So under X11 with those two monitors the window, called from the left one, goes to the right one's corner; from the right one it goes to x = 1600 + 3520 - 521 - 7, outside both. With one monitor the values are right. This is by reading the code and that measurement; it hasn't been looked at on an X11 desktop, where the window manager may move the window back.

The same values are used in three more places:
- CompactCallWindow.qml moveBy() keeps a dragged window inside them, on Wayland's layer shell too, so there it can be dragged past its monitor's edge.
- CallMonitorSuggestion.qml centres itself in them (X11 only; the layer shell centres it otherwise), and measures its 70 px from the monitor's top, not the work area's.
- CallWindow.qml hands Screen.desktopAvailableHeight to setShareScreen as the shared screen's work-area height, which goes to the others with the sharer's screen size.

SharedDisplayWindow.qml uses them only where there is one monitor, so it's right as it is.

TASK-0801's desktop/src/work_area.rs and native.cpp x11_work_area() know a monitor's work area under X11; elsewhere QScreen::availableGeometry() is the monitor's own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With two monitors under X11, the compact call window opens in the bottom right corner of the work area of the monitor the call window is on
- [ ] #2 Dragged, it stays inside that monitor, on Wayland's layer shell too
- [x] #3 The suggestion under it is centred on that monitor, 70 px below its work area's top
- [x] #4 The work-area height sent with a screen share is the shared monitor's own
- [x] #5 A test with two screens (Qt's offscreen platform takes a screen list) fails with the old placement
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: With several monitors the small call window opens in the bottom right corner of the work area of the monitor the call window is on, under X11 and on Wayland, and "Don't need the floating window?" is centred on that monitor, 70 px below its work area's top. A dragged small window ends at its monitor's edges on Wayland's layer shell; under X11 it stays where it is dropped and goes back to the corner if that monitor is unplugged. Each call and each share start in the corner. A share tells Teams the shared monitor's own work-area height, and Annotate opens over the monitor that is shared.

WindowTool.workArea(screenName) gives one monitor's work area (TASK-0801's x11_work_area under X11), work_area.mjs has the arithmetic. A QML test can ask for its own monitors with "// qml-test-screens: <json>"; CI's glue test runs on two. The first version was written with Gemini Neon, reviewed and corrected with Claude; the Annotate part was written with Claude.

Measured in two cloud runs on 2026-12-28 with the real app, mock services and a drawn call (first run: the first version; second run: with the drag's fix and the Annotate part). "Main" is 4e6fc3a1b8, the commit this stands on.

X11 (Xorg's dummy driver, 1600x900 with a 28 px panel on top, 1920x1080 right of it with 40 px at the bottom; the small window is 521x248):
- Call window on the second monitor: small window at 2992,757, the question at 2420,70. On the first: 1072,617 and 660,98. Each is whole on that monitor (#1, #3).
- Main: 1548,797 from either monitor, across both of them; the question at 3220,70 from either.
- Dragged from the second to the first monitor by the window system: no jump on the way, it stays at 1042,465, and there again after restoring and minimising. Its monitor unplugged: 1072,617, the first one's corner. Five times unplugged, the app was alive to the end. Main's own X11 part ended at the drag (the run's script moved the pointer off the screen), so main's unplugging wasn't measured.

Wayland (headless KWin 6.6.7, LayerShellQt, two 1920x1080 monitors; places as KWin lists its windows):
- What changed: the small window is on the call window's monitor now, 3312,797 on the second and 1392,797 on the first. Main's stayed on the second, where it had opened first, when the call window was on the first.
- The question: only the monitor OST gave it was read (the second, then the first; main: the first both times). KWin's own line for it was cut off in the run's output.
- A drag there wasn't measured in the app, only in the QML test.

#2 is open: on the layer shell OST moves the window itself and stops at the monitor's edges (test_dragged_it_stays_on_its_monitor). Under X11 the window manager moves it, as before, so OST doesn't hold it there: it stays where it is dropped, on another monitor too, and "stays inside that monitor" isn't met there. If Teams' own small window doesn't stay on its monitor either when dragged, the criterion changes, not the code.
#4: test_a_share_sends_its_own_monitors_sizes; no share was started in the runs.
#5: tst_call_monitor_work_area.qml runs on two monitors. With the old placement put back, test_the_small_window_is_in_its_own_monitors_corner and test_dragged_it_stays_on_its_monitor fail; 11 such drills on 2026-12-28 were red where expected, and so were those for the later changes. 20 of 20 pass on Qt 6.10.2 and 6.11.2.
The desktop's Rust tests in the second run: 1890 passed, 0 failed. The call's end and the start of a share putting the window back came after that run; it is QML only and has its own tests.

After those runs, on 2026-12-31: the small window goes by the call window's monitor instead of its own screen, which with Qt 6.10.2 under X11 could end in a crash when a monitor was unplugged, and a panel that grows or moves is followed again. The binding also reads what Qt says is free of the whole desktop, which changes with the panels, and the work area is asked for again each time the window shows. Measured with the real window files, stand-ins for the backends, Xvfb and Qt 6.10.2; the whole app hasn't run with it.

Teams 26334, by reading its code only, nothing measured: a share's start puts the small window back in the corner. Without a kept place its older window code takes the shared screen's monitor, else the primary one; OST keeps the call window's, as this task asks. What it does for the next call isn't settled (docs/spec/call-and-meeting-window.md).

To look at in Teams, in one live look with two monitors:
- Dragged towards another monitor, does its small window stay on its own (#2)?
- Which monitor does it open on: the call window's, the shared screen's or the primary one?
- Where does the next call's open after the last one's was dragged, and a breakout room's?

NOT RUN: a real desktop with two monitors.
<!-- SECTION:NOTES:END -->
