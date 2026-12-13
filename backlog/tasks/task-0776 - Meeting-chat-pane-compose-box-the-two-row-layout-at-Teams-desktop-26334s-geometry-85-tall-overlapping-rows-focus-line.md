---
id: TASK-0776
title: >-
  Meeting chat pane compose box: the two-row layout at Teams desktop 26334s
  geometry (85 tall, overlapping rows, focus line)
status: To Do
assignee: []
created_date: '2026-12-13T17:34:00Z'
updated_date: '2026-12-13T17:37:00Z'
labels:
  - parity
  - desktop
  - compose
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured by the meeting-extras agent (2026-12-13 17:31 UTC, testpc2, Teams desktop 26334, over CDP): a meeting chat's side pane at a 1008 x 712 window, with the compose box in its compact two-row (multiline) layout. Passed to the compose agent because it is the shared ComposeBox.

Teams:
- The whole box is 331 wide and 85 tall (x 663-994, y 603-688).
- The editor row is a div 331 x 42 at its top: a 1 px #E0E0E0 edge on the top and both sides (none at the bottom), radius 6 6 0 0, white. The ckeditor in it is 329 x 38 at (1, 1), padding 10 16 8 12, and its viewport has a 3 px bottom margin.
- The toolbar row (simplified-compose-bottom-toolbar) is 331 x 45 and starts 40 below the box's top, so the two rows overlap by 2 px. It has a 1 px #E0E0E0 bottom edge and radius 0 0 4 4.
- Focused: the toolbar adds box-shadow inset 0 -4px 0 -2px #4F52B2, a 2 px brand line 3 px above the box's bottom (y 685-686). Nothing else changes.
- The toolbar's buttons are 32 x 32, 6 under the toolbar's top. More options is on the left, 1 in from the box's edge. On the right are expand-compose at +123, UnifiedFunPicker at +155, FilePicker at +187, the Loop popup at +219, messaging extensions at +251 and Send at +292 (x relative to the box).

OST (harness build, ost-test3, same window): the box spans about y 604.5-686, about 81.5 tall. Its top hairline is split across two pixel rows and its bottom is about 1 px higher than Teams'. Once TASK-0772 fixes the pane gutter (paneComposeGut 12 to 14), what's left is inside ComposeBox's multiline layout: the height, the rows' overlap, the top and bottom radii and the focus line.

Screenshots (meeting-extras agent's scratch): shots/s15-compose-unfocused.png, s15-compose-focused.png, s14-ost-own.png.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The two-row box in a meeting chat pane matches Teams: 85 tall at a 1008 x 712 window; the editor row 42 tall with a 1 px edge on the top and sides only, radius 6 6 0 0; the toolbar row 45 tall, 2 px over the editor row, with a 1 px bottom edge and radius 0 0 4 4; within 1 px
- [ ] #2 Focused, only a 2 px brand line 3 px above the box bottom appears (Teams: inset 0 -4px 0 -2px), as Teams
- [ ] #3 The toolbar buttons are 32 x 32, 6 under the toolbar top, at Teams x for more options, expand, emoji and GIFs, attach, Loop, apps and Send
- [ ] #4 Compared side by side with Teams desktop 26334 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- From the meeting-extras agent (2026-12-13): with TASK-0772 (#519) the meeting chat pane's Loaders sit flush on the right and at the bottom, as Teams' message-pane-footer does, and the box's bottom edge moves from 686 to 687. Teams' is at 688. The last pixel is inside ComposeBox: OST leaves 19 px under the box against Teams' 18. Grow the box to 85 upwards from a bottom at 688, so that its top lands at 603 as Teams'.
<!-- SECTION:NOTES:END -->
