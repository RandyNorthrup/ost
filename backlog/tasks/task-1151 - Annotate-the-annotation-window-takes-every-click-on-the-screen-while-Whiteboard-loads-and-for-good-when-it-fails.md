---
id: TASK-1151
title: >-
  Annotate: the annotation window takes every click on the screen while
  Whiteboard loads, and for good when it fails
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-25T12:41:00Z'
updated_date: '2026-12-27T02:51:00Z'
labels:
  - sharing
  - wayland
  - accessibility
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in s1152 (2026-12-25, nested sway and Hyprland on linuxlt, no account): the board didn't load ("APPHOST Whiteboard failure"), and the invisible annotation window still took every click on the whole screen, over all windows (the overlay layer), OST's call window included. The same holds while the board is still loading, on a slow line for seconds. AnnotationOverlay.qml has no loading or failure path, and its input region can't say "nowhere" (a width or height of 0 means the whole window).

Taking every click outside Whiteboard's click-through mode is Teams' own behaviour once the board is there; before it is there, and when it never comes, nothing should be blocked.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What Teams 26334 does while the annotation board loads and when it fails (the annotation container's loading and error states, any time limit and its message) is read from its code and written down
- [ ] #2 Until the board is there, the annotation window takes no clicks: they reach the windows below, checked in a compositor sandbox with no account
- [ ] #3 When the board fails to load, or hasn't loaded within the time limit, the window closes, Annotate is off again and a message says so, in Teams' words where Teams has them
- [x] #4 Behaviour tests for loading, failure and the time limit, each red-drilled
- [ ] #5 While sharing, the failure message shows where Annotate was pressed: under the Sharing control bar (expanded until dismissed), besides the call window, which is minimized during a share
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. AnnotationOverlay.qml takes no pointer from the moment it shows until Whiteboard says the board loaded (its loadingCallback with success): setWindowInputRegion with a negative width and height means nowhere (native.cpp: Qt::WindowTransparentForInput, which Qt's Wayland window turns into an empty input region at once). A click-through region Whiteboard asks for before then is kept and applied when the board is there.
2. Whiteboard's loadingCallback without success, its "failure" event, or no success within the time limit (60 s): the window signals failed. The call window then stops Annotate (contentShareStop), drops the window at once, and shows Teams' content error: "Can't display content" / "There was a problem displaying the content." (calling kdqhvf1v2 / k8vrojtc5).
3. Behaviour tests (desktop/tests/tst_annotation_board_wait.qml): no pointer before the board, the whole window after it, an early click-through region kept, failure, the failure event, the time limit; the call window's stop, close and message. Each red-drilled.
4. Its own commit on task-1085-annotation-keys; the no-account sandbox check (clicks reach the window below) in a later linuxlt slot.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334, read from its code (whiteboard-renderer, 648378, 600612; 2026-12-25):
- While the board loads, the renderer has no loading state and no time limit: its window gets the share's bounds, and only Whiteboard's own startClickThroughMode shrinks it to the toolbar. What Teams' Electron window does with clicks before then is in Teams' main process, which isn't in these files.
- When Whiteboard reports a failed load (loadingCallback(false, reason)), the renderer logs "Unable to load whiteboard … Reason" and fails its telemetry scenario; the window stays until Annotate is stopped. No message.
- When the session's renderer can't start (RendererInitFailed, also on admin policy), Teams shows its content-sharing error alert: "Can't display content" / "There was a problem displaying the content." A failed Annotate start (handleStartAnnotationError) is only logged.
- So OST goes further than Teams here on purpose: Teams' window stays and blocks on failure; OST closes it and says so, with Teams' own error text.

2026-12-25, after review:
- Every failure now gives up, also after the board was there (a failed loadingCallback once the toolbar had counted, a notifyFailure while still loading), once; the window then takes no pointer again. Only the time limit stops once the board is there. Left out on purpose: Whiteboard's notifyFailure after its own notifySuccess. Teams' app host ignores it (764290: its app state machine allows appInitialization.failure only from Loading or LoadingWithoutSpinner; in Loaded, "Not allowed to process notify failure event"). OST's own host failures (address, ssrToken, blocked) all come before the app runs.
- Qt: the nowhere region relies on QWaylandWindow::setWindowFlags calling updateInputRegion, which sends an empty wl_region for Qt::WindowTransparentForInput. Read in Qt 6.10.2 (CI's and Ubuntu 26.04's) and in 6.11 (qtbase src/plugins/platforms/wayland/qwaylandwindow.cpp): the same in both. Like setMask, it takes effect at the surface's next commit.
- Unproven: whether the alert in the call window is seen at all while it is minimized during a share. Annotate is pressed in the Sharing control bar, so the same alert now also shows under the bar (AC #5); the real check needs a live share.
- Unproven: whether Whiteboard in annotation mode sends loadingCallback(true). It was seen for the meeting board (2026-11-16). Its toolbar asking for click-through also counts as the board being there.

- c32961770 (coordinator review): the failure notice ends with its call (a new call, state calling/connecting, or a new Annotate clears it; the end screen keeps it), and a failure event's reason is kept: the no-event check runs after the event (Qt.callLater) and only if the app has not succeeded.
- 226e16901: a failure that reaches the call window once Annotate is already off (its window on its way out) shows no notice and stops nothing; the deferred check is guarded on the window still being there (no TypeError when it is gone).
- Drills: D1-D16 each red at its own test row (D13 notice kept into a new call, D14 into a new Annotate, D15 no-event path first, D16 notice after Annotate is off); the worktree clean after each. Local: tst_annotation_board_wait 16 and tst_sharing_control_bar 6 pass; quick-check passed on 226e16901. qmllint, qml-tests and harness-tests on GitHub still to run.
- AC #2's sandbox check uses the harness build of c32961770 (GitHub run 51793258743, sha256 d0d90d3b…, vetted): its legs show the annotation window alone, without the call window, so the later commit does not change them.

AC #2, sandbox reading s1151 (2026-12-25 19:14-19:21 UTC, linuxlt, nested sway, Hyprland and KWin, no account; harness build of c32961770, sha256 d0d90d3b…; control = the build before, a806530b…): 3 presses on the main window's spot and 5 letters, right after the annotation window showed and 65 s later. The fix: the annotation window took 0 presses on all three (sway and Hyprland 3 of 3 reached the main window below, KWin 1 of 3), letters 5 of 5 to the main window, one set_input_region. Control: the annotation window took all 3 presses on all three, no set_input_region. A plain layer surface without OST, its input region empty, passed 3 of 3 presses to the window below on sway and Hyprland and 0 of 3 on nested KWin, so KWin's count is the nested compositor's (a closer look follows). Not ticked: with no account the board failed at once ('annotation board not loaded: failure address'), so both readings were taken after the failure, not while a board loads; the signed-in reading comes with the next linuxlt slot that has an account. Log: ~/.cache/ost-agents/shell-bins/s1151/runner/s1151/run.log.

2026-12-26 (finisher): branch task-1151-annotation-board-r1, rebased onto main 07b85002e without conflicts; code and tests as at 226e16901.
- #4 ticked: tests for loading, the failure and the time limit; D1-D16 (above) were red at 226e16901 and weren't run again, since neither the code nor the tests changed. Local on the rebased branch: tst_annotation_board_wait and tst_sharing_control_bar passed.
- clippy on GitHub green (run 52018868830).
- On a test tree with this and three other finished branches merged: 6098 Rust tests passed, none failed (run 52023746361); all 172 QML test files on Qt 6.10.2 (run 52022686446); CI's qmllint green.
- Two Rust drills on that tree (runs 52026201984 and 52027902321), each red at the asserts predicted before the run in a_window_taking_every_click_ignores_the_pointer_until_pressed_in and in_click_through_mode_its_toolbar_follows_the_pointer: the keyboard step ignoring that the window covers the screen; keeping "used" when it's deactivated, and ignoring the cover's end.
- Open: #2 with a signed-in account while a board loads (the sandbox reading above was taken after the failure); #3 and #5 in a real share (the message in the call window and under the sharing bar); whether Whiteboard in annotation mode sends loadingCallback(true).

- 2026-12-27, after the coordinator's review: annotationGaveUp is reset as a NEW Annotate starts, no longer as Annotate goes off. The loader's address (annotationFrameUrl) and the reset hang on the same change of `annotating`, in no promised order. It really happened: with the old line the new test test_a_failed_board_makes_no_second_window counts 2 windows once Annotate is off, 1 expected, so after a failed board the window came back over the whole screen for a moment.
- That test's drills, each red where predicted: the reset as the board fails (2 windows, 1 expected, while Annotate is still on); no reset at all (1 window, 2 expected, at the next Annotate). tst_annotation_board_wait: 17 passed. So the code isn't as at 226e16901 any more in this one line of CallWindow.qml.
- Built so far on branch task-1151-annotation-board-r1, one pull request with the annotation window's keyboard part (TASK-1085 #1): all of #1 and #4; #2, #3 and #5 built, open for the live look. To be looked at before a feature release: one real Annotate for longer than a minute, whether Whiteboard says its board is there (else the time limit would close a working board).

- Built so far (#1106): #1 and #4 whole; #2, #3 and #5 built and tested, open for the look in a real share.
<!-- SECTION:NOTES:END -->
