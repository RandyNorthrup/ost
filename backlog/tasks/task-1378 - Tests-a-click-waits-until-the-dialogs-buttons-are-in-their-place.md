---
id: TASK-1378
title: 'Tests: a click waits until the dialog''s buttons are in their place'
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-28T03:26:00Z'
updated_date: '2026-12-28T03:37:00Z'
labels:
  - bug
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
test_discard_by_mouse of tst_create_team_dialog_keys.qml was red twice in CI on 28 December 2026, with nothing changed in the dialog or the test. After the click on Cancel no question came. The clone form shows no Cancel, so its row of buttons places Create alone. When the next form shows Cancel again, the row places it at the next frame only; until then it lies under Create, and the test's click went to Create, which is off. Nobody using the app can click there: the row is right in every frame drawn.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Shown that the dialog itself is right in the first frame drawn
- [x] #2 The test waits for the layout before it clicks, and stays green in the order that makes it red without the wait
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Find what the test's click meets in CI's image, force that order, wait for the layout before the click.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Test only, 28 December 2026.
- Cause: the clone form has no Cancel, so its row of buttons (a Row) places Create alone. A Row places what has changed at the next frame. test_discard_by_mouse waited for no frame between opening the next form and its click, so now and then Cancel was still under Create, at x 630 instead of 526, and the click was lost.
- Seen in CI's image (Qt 6.10.2), in fresh processes: red in 9 of 1,460 runs of the whole file, in 44 of 200 when only the clone test ran before it, in 0 of 200 alone. Cancel was at 630 in all ten red runs whose state was kept.
- #2: with the clone form drawn just before and no frame until the click, red 39 of 40 times without the wait and green 40 of 40 with it (Qt 6.11.2).
- #1: in 80 frames drawn after the change from the clone form to a template's, Cancel was at its place in every one, so in the app nobody can click there before.
- Not checked here: the other tests that click by mouse.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The dialog's test clicks Cancel only once the row of buttons is laid out. It was the test, not the dialog.
<!-- SECTION:FINAL_SUMMARY:END -->
