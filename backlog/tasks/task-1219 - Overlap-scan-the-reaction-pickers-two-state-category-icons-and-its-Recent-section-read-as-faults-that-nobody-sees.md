---
id: TASK-1219
title: >-
  Overlap scan: the reaction picker's two-state category icons and its Recent
  section read as faults that nobody sees
status: Done
assignee:
  - '@claude'
created_date: '2026-12-26T13:42:00Z'
updated_date: '2026-12-27T01:26:00Z'
labels:
  - testing
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the translucency sweep's chat-pop-reactions scene (test-infra slot ti1197, 2026-12-26, light, its window picture kept), the overlap scan reports 12 findings that the picture does not show:
- 11 "picture cut off": each tab icon of the picker (EmojiPanel.qml's CategoryIcon) is an Image 20 x 40 in a 20 x 20 Item with clip, on purpose: the SVG holds two states and the clip shows the top one. All 11 tab icons look whole in the picture.
- 1 "surface without a background over picture": the scan takes the Recent section's delegate (a plain Item in the ListView's content, its own content the "Recent" heading and three 5 px dots) for a surface laid over the list, because another child of the list's content painted before it crosses it; under it it lists four FluentIcons (20 and 16 px) at 1071,105 / 1097,107 / 1121,105 / 1167,105, where the picture shows only the first row's emoticons. Which item those icons belong to is the first thing to find.
The small grey dots between some emoticons are the skin-tone mark: Teams 26334's picker draws one too (showDiversityIndicator, on in the reactions picker), so they are no finding.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A two-state icon clipped to its top half on purpose (an image exactly twice its clipping parent's height, at its top) is not reported as picture cut off; an image cut anywhere else still is, with a red drill
- [x] #2 What the scan took for a surface without a background over the Recent section is named (the item, and the four icons under it), and the finding goes or stays for that reason, with a red drill if it goes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Name the item and the four icons of the Recent finding. 2. Allow a two-state icon clipped to its top state, by its exact shape. 3. Leave out what an opaque fill hides under a surface without a fill of its own. 4. Synthetic trees for both, a drill for each.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#2, what the scan took for the surface: the Recent section of the picker's list, a plain Item without a fill; the other child of the list's content it crossed is the ListView's own empty highlight item. The four icons under it are the 1:1 chat header's Audio call, More call options, Start a group chat and Find in chat: in the window under the picker, hidden by the picker's own opaque background.

Drills (node --test desktop/tests/overlap_check.test.mjs, each red at its own test only): the allowance out; the opaque-fill filter out; any taller image taken for two states; a clip that is itself cut further out ignored.

Not done: the sweep's chat-pop-reactions scene wasn't scanned again; the tests use trees built from the numbers above.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The overlap scan no longer reports the reaction picker's tab icons (a 20 x 40 image of two states in a 20 x 20 clip, its top state whole) as cut off, nor the picker's Recent section as bare over icons that the picker's own background hides. Any other cut image, and a section whose background lets the window show, are still reported.
<!-- SECTION:FINAL_SUMMARY:END -->
