---
id: TASK-1219
title: >-
  Overlap scan: the reaction picker's two-state category icons and its Recent
  section read as faults that nobody sees
status: To Do
assignee:
  - '@test-infra-agent'
created_date: '2026-12-26T13:42:00Z'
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
- [ ] #1 A two-state icon clipped to its top half on purpose (an image exactly twice its clipping parent's height, at its top) is not reported as picture cut off; an image cut anywhere else still is, with a red drill
- [ ] #2 What the scan took for a surface without a background over the Recent section is named (the item, and the four icons under it), and the finding goes or stays for that reason, with a red drill if it goes
<!-- AC:END -->
