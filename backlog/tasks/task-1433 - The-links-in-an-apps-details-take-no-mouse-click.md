---
id: TASK-1433
title: The links in an app's details take no mouse click
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-31T15:07:00Z'
updated_date: '2026-12-31T15:08:00Z'
labels:
  - bug
  - qml
  - store
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In an app's details (Store, View details) a mouse click on "Microsoft AppSource", "View Terms", the developer's name, "View detailed permissions" and the languages' "n more" does nothing; Enter works. Only on main, since TASK-0673 (199991f89e, 2026-12-28), in no release. Cause: their TapHandler has ReleaseWithinBounds and sits on the Text itself. A Text takes the left press and gives it back, the Flickable under it gets it, and the handler's grab is cancelled (Qt 6.10.2 and 6.11.2). LoopCard.qml's description has the same pattern; its click works in the compose box today because no list or MouseArea lies under it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every link in an app's details takes a mouse click, proven by a test that is red without the fix, on Qt 6.10.2 and 6.11.2
- [x] #2 qml_nested_taps.py fails on an exclusive TapHandler that sits on a Text itself, with a drill; none is left in desktop/qml
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find what takes the click away: the link in small, on a row, over a MouseArea, in a Flickable, on both Qt versions.
2. The handler on an Item over the words, as in 1db09347dd; a test that clicks every link.
3. The same pattern as a finding of qml_nested_taps.py, which advises that policy.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: tst_app_details_dialog.qml, test_a_link_takes_a_click (five links): with main's AppDetailsDialog.qml all five red (0 clicks), with the fix 44 of 44 on Qt 6.10.2 and 6.11.2, three repeats green (2026-12-31).
AC #2: lost_taps() in tools/lint/qml_nested_taps.py; on main's two files it names AppDetailsDialog.qml:325 and LoopCard.qml:184 and the lint fails; none left. Three tests in test_qml_nested_taps.py.
LoopCard's link settings: clicked in a real ComposeBox before the change, the signal came (6.11.2), so that place was no fault. Not tried in the running app: tests only.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The links in an app's details open on a mouse click again; the keyboard always worked. The check for nested taps now also fails on a tap handler that would lose its click this way.
<!-- SECTION:FINAL_SUMMARY:END -->
