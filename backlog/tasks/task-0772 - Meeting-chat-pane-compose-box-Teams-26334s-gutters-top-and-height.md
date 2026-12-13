---
id: TASK-0772
title: 'Meeting chat pane compose box: Teams 26334''s gutters, top and height'
status: In Progress
assignee:
  - '@claude-meetx'
created_date: '2026-12-13T16:58:00Z'
updated_date: '2026-12-13T17:34:00Z'
labels:
  - calls
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the meeting chat pane at 1008x712, Teams 26334's compose box (testpc2, 2026-12-12/13, screenshots meetx scratch shots/s9-teams-msg.png) spans x 663..993 (331 wide) with its top edge at y 603 and its bottom edge at 687 (a 2 px brand focus line at 685-686 while focused). OST's (shots/s14-ost-own.png, harness build) spans 661..994, its top hairline split across 604/605, its bottom at 686, so it is 2 px further left, 1 px further right, about 1.5 px lower at the top and 1 px shorter. The side gutter is the pane-only paneComposeGut (12). Teams' box sits 14-15 in. Read Teams' compose container (gutter, border, radius, padding, editor and toolbar rows, focused and unfocused) over CDP and match it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The meeting chat pane's compose box has Teams' left and right gutters, top and bottom edges and height at the same pane size, focused and unfocused
- [ ] #2 Its border, radius and focus line match Teams'
- [x] #3 Side-by-side measurements in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 (testpc2, ost-test2 alone in a Meet now, 1008x712, CDP, 2026-12-13 17:31 UTC):
- message-pane-footer spans 649..1008 (359 wide). The compose box spans x 663..994, 14 in on each side; y 603..688 (85 tall).
- Editor row: 331x42 at 663,603, with a 1 px #E0E0E0 top and side edge, radius 6 6 0 0. ckeditor padding 10 16 8 12.
- Toolbar row: 331x45 at 663,643 (overlapping the editor row by 2), with a 1 px #E0E0E0 bottom edge, radius 0 0 4 4. Focused: inset 0 -4px 0 -2px #4F52B2 (a 2 px brand line at 685-686).
- Toolbar buttons: 32x32 at y 649; send at 955.

OST (harness build): box 661..994, about 604.5..686.
- The side gutter is the pane-only paneComposeGut (12, now 14). The call window's side pane insets its content 1 px on the right, so the right edge sits 1 px in from Teams'.
- The rest (the box's height, row overlap, radii, focus line) is ComposeBox's multiline layout, which the main chat uses too. On the coordinator's instruction I sent it to the compose agent (aca7b8faddff77560) to land with its compose work, so ACs #1-2 are partly theirs.
<!-- SECTION:NOTES:END -->
