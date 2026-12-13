---
id: TASK-0769
title: >-
  Message column at Teams desktop's x in wide windows: OST's rows (system
  messages, avatars, names) sit 5 px left at 1600 px
status: To Do
assignee: []
created_date: '2026-12-13T16:12:00Z'
updated_date: '2026-12-13T16:17:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen while checking TASK-0706 (2026-12-12, testpc2, Teams desktop 26334 at a 1600 x 852 page, OST as test2 at the same size, chat "OST Test 3").

Teams draws a system message (ChatControlMessage, data-tid chat-pane-item) as a 30 px row:
- the row starts at x 522;
- its 20 px icon is 7 in (529), y +8.2;
- its text starts 41 in (563), y +10.2.

OST's event rows put the icon at 524 and the text at 558: 5 px left of Teams', for every event row (member added, renamed, call, recording, Show hidden chat history...). The text lands 5 px left of the message column that Teams lines it up with (the author line's x).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every system message row (calls, members, renames, recordings, hidden history...) puts its icon and text where Teams desktop does, within 1 px, checked live against Teams on testpc2
- [ ] #2 Compared side by side in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Correction from the same captures (h706c, 1600 x 852): it isn't only system messages. Others' avatars start at 523 in Teams and 518 in OST, and the author lines at 563 and 558. So OST's whole message column is 5 px left at this width. At 1384 px (the earlier audit sessions) the column matched.
- Teams' chat-pane-item: x 420, 950 wide at a 1384 page (conversation 996 wide); x 522, 952 wide at a 1600 page (conversation 1212 wide).
- OST's centring (colShift: (width - 14 - 1042) / 2, runway 1042 from TASK-0615's web measurement) gives a different left edge. Teams desktop's runway and centring need measuring at several widths first.
<!-- SECTION:NOTES:END -->
