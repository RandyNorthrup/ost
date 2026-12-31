---
id: TASK-1443
title: >-
  X11 with Qt 6.10: unplugging the monitor that shows the small call window
  crashes OST
status: Done
assignee:
  - '@claude'
created_date: '2026-12-31T20:29:00Z'
updated_date: '2026-12-31T20:30:00Z'
labels:
  - bug
  - desktop
  - calls
  - x11
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With two monitors under X11 and Qt 6.10.2, OST ends with a segmentation fault, and the call with it, when the monitor that shows the small call window goes away. Releases up to 0.6.15 have it. The small window is the one you get when you minimize a call.

CompactCallWindow.qml worked out its x and y from its own screen. Qt changes that screen while x and y are being set one after the other, so the two bindings ran into a loop ("Binding loop detected for property x", three times), and then came the crash. In three core dumps it was in the same place, QXcbWindow::handleConfigureNotifyEvent in Qt's X11 plugin; which object was gone there isn't known. Found while checking a review of #1670 (TASK-1251, the same window's place with several monitors).

Measured on 2026-12-31 with the real window files, stand-ins for the backends and Xvfb with two monitors, the second taken away with xrandr:
- Qt 6.10.2: main at 4f37b69661 crashed in both runs, 0.6.15 in all three. The call window needn't have been moved before.
- Qt 6.11.2: neither crashes, one run each with five unplugs.
- Qt 6.12.1: main doesn't crash, one run. 0.6.15 couldn't be measured there.

Of 0.6.15's packages, the Ubuntu 26.04 .deb goes with Qt 6.10.2. The AppImage and the tarball carry 6.12.1, Debian testing's and Ubuntu 26.10's .deb were built with 6.11.2, Fedora's with 6.12.1, and the Flatpak is on the KDE 6.11 runtime.

Not run: the whole app, a real monitor, Wayland.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With two monitors under X11 and Qt 6.10.2, taking away the monitor that shows the small call window doesn't end OST, and the window goes to the corner of the monitor that is left
- [x] #2 A QML test fails when the small window works out its place from its own screen again
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The place comes from the call window's monitor now, which CallWindow.qml hands to CompactCallWindow (its own screen is only read to see whether a dragged window still lies on a monitor).

#1: the same measurement with the fix, Qt 6.10.2: 5 runs with five unplugs each, no loop, no crash; the small window went to the first monitor's corner, 1072,577. The branch's head before the fix, which still used the window's own screen, crashed in 5 of 5. "Don't need the floating window?" was open during 12 more unplugs, no crash.
#2: test_shown_before_it_still_follows in tst_call_monitor_work_area.qml fails on Qt 6.10.2 with that head's files (the loop, and the window on the old monitor) and passes with the fix. On 6.11.2 it passes with both, so only CI's 6.10.2 guards it. A QML test can't take a monitor away; the crash itself was only looked for in the measurement.

A small example without OST shows the loop but didn't crash (two runs).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The small call window is placed by the call window's monitor, not by its own screen. On X11 with Qt 6.10.2 OST no longer crashes when that monitor is unplugged; measured with the real window files, not in the whole app.
<!-- SECTION:FINAL_SUMMARY:END -->
