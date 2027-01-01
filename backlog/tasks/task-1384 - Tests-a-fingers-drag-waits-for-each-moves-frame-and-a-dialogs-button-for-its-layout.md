---
id: TASK-1384
title: >-
  Tests: a finger's drag waits for each move's frame, and a dialog's button for
  its layout
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-28T04:59:00Z'
updated_date: '2026-12-28T04:59:00Z'
labels:
  - bug
  - testing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Four QML tests depend on a frame coming in time. Three drag a list with a finger and send all the moves at once (tst_nested_taps_files, tst_nested_taps_drags, tst_search_suggest_click_through); with no frame in between, nothing scrolls and they fail. tst_contextless_open_button moves the mouse to the dialog's Open button before the button is in its place. On a busy machine each can fail by chance.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The three finger drags pass at any time between frames from 0 to 200 ms
- [x] #2 The Open button's test passes at the same times
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One helper for a finger's drag that waits for the frame of each move, used by the three files.
2. The Open button's test waits for the dialog's layout.
3. Each file at five frame times, and red without the waits.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests only, 28 December 2026.
- The finger drags: Qt Quick hands on only the last of a finger's moves that come within one frame. The three tests sent all their moves at once, so when no frame came in between, nothing scrolled ("the list moved 0"). A person's drag lasts many frames; with a frame after each move the lists scroll at any frame time, so the app is right. NestedTapCase.qml has fingerDrag() for it now, and the three files use it.
- The Open button: the test took it as settled when it stood still for three looks, which can all fall before the dialog's first layout. It waits for the layout now.
- Found by a run of all 91 QML test files that click by mouse, four times at each of nine frame times from 0 to 200 ms, on Qt 6.10.2 and 6.11.3. Red there each time or nearly: tst_nested_taps_files and tst_search_suggest_click_through from 12 ms between frames, tst_nested_taps_drags from 25 ms, tst_contextless_open_button at 200 ms. The usual time in a test is 5 ms; a busy machine can take longer. Whether CI ever failed for this wasn't looked up.
- #1, #2: the four files pass on Qt 6.11.2 at 0, 5, 25, 90 and 200 ms, and on 6.10.2 at 5 and 90 ms. Without the wait for the frame tst_nested_taps_files and tst_search_suggest_click_through are red at 90 ms, without the wait for the layout the button's test at 5, 90 and 200 ms.
- tst_fun_picker_keys was red at 0 ms in the same run; TASK-1359 has already cured that.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Three finger drags and the Open button's test no longer depend on how fast frames come. The app was right in all four.
<!-- SECTION:FINAL_SUMMARY:END -->
