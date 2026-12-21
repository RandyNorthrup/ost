---
id: TASK-0936
title: >-
  Add an agenda on an invitation's page beside Activity, as Teams 26334 draws it
  and what it does there
status: To Do
assignee: []
created_date: '2026-12-21T05:48:00Z'
labels:
  - desktop
  - parity
  - calendar
dependencies:
  - TASK-0913
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 shows an Add an agenda row under the description on an invitation's page beside Activity, for an attendee too (cal41, Teams 26334.1703.5459.7547 on testpc2, ost-test2 invited by ost-test3, 2026-12-21). OST's form has the row only on pages it can edit (MeetingForm's agendaBox, hidden when read-only), so an invitation's page has none.

Teams (cal41_<theme>_folded.json in the calendar agent's audit folder, a page from x 488): a 32 px icon box at x+32 (#424242 / #D6D6D6 / white) and a button from x+74, 605.5 x 44, radius 4, #F5F5F5 / #3D3D3D / High contrast #1AEBFF with a 1 px white edge; Add an agenda 14/400 #242424 / white / white, 13 in. It sits about 31 under the description.

What pressing it does for an attendee isn't known yet: an attendee can't change the organizer's body, so it may open the meeting's notes or ask the organizer. Check it in Teams first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Add an agenda does on an invitation's page in Teams 26334 for an attendee is recorded here (checked in Teams with test accounts)
- [ ] #2 An invitation's page beside Activity shows Add an agenda under the description with Teams 26334's icon, size, colours and spacing, and pressing it does what Teams does
- [ ] #3 Compared side by side with Teams 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh)
<!-- AC:END -->
