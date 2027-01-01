---
id: TASK-0775
title: 'Chat list: no gap under the Copilot row, as Teams 26334'
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-13T17:21:00Z'
updated_date: '2027-01-01T04:23:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12/13, Teams desktop 26334 on testpc2 (OST Test 2, Light, Chats pill on) beside OST at the same window size.

Teams: Copilot (list-item-metaos-copilot) is 32 tall at y 154 and the next section header (Favorites) starts at 186, right under it. Between sections there is 8 (Favorites ends at 250, Chats starts at 258), and each section's group has padding-top 4, as in OST.
OST: ChatList.qml puts a 4 px spacer under the Copilot row, so Favorites starts at 190 and every section and row below sits 4 px lower than Teams'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The first section starts right under the Copilot row, as Teams 26334 (no spacer)
- [ ] #2 Compared side by side with Teams desktop 26334 on testpc2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: the spacer under Copilot is gone. In Teams 26334 (2026-12-15) Quick views starts right under Copilot (y 154 + 32 = 186); OST's matching position wasn't read in the same session, so #1 and #2 wait for the next look.

Closing sweep 2026-12-24: spacer removed on main (f09bcee2c), not proven: #1 OST's first section y never read against the Copilot row's bottom, no test; #2 no recorded side-by-side with Teams 26334.

Backlog collection 2026-12-25 (status checked against origin/main 5a02ebc4d): In Progress, not To Do: the spacer's removal is on main (f09bcee2c). #1 and #2 still need OST's first-section position read against Teams 26334 side by side.

State check 2026-12-26 (shell, against origin/main babc5d5f7): as on 12-25: the spacer's removal is on main (f09bcee2c); #1 and #2 need OST's first-section position read against Teams 26334 side by side. In Progress stays, nothing ticked.

Measured 2027-01-01 04:19 UTC, OST's side, with the real program against ost-mock-services (commit 7f7fc5f3db, 1600 x 900, Light and Dark): the Copilot row ends at y 186 and Quick views begins at y 186, no gap. Both criteria stay open for the same place in Teams.
<!-- SECTION:NOTES:END -->
