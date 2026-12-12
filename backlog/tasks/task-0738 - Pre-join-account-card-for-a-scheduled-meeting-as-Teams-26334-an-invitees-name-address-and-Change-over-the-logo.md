---
id: TASK-0738
title: >-
  Pre-join account card for a scheduled meeting as Teams 26334 (an invitee's
  name, address and Change over the logo)
status: To Do
assignee: []
created_date: '2026-12-12T07:08:00Z'
labels:
  - calls
  - pre-join
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 on testpc2 (ost-test2, 2026-12-12 07:04 UTC, CDP) opened OST Test 3's scheduled meeting "OST prejoin header check" (from its msteams:/l/meetup-join link). Its pre-join showed the account card hanging under the title row and banner: white, 290 x 66 at y 68 (under a 36 px banner), shadow (0 0 2 rgba(0,0,0,.12), 0 2 4 rgba(0,0,0,.14)), with the 40 px picture, "OST Test 2" 14/600, "ost-test2@scnetsolutions.com" 12/400 on a 17.1 px line and "Change" (12, brand, underlined). The logo sat 19 px under the card in the large layout and 25 in the compact one. OST shows its account card only for a meeting opened from a Teams (free) link (PreJoin.fromLink); for this scheduled meeting OST showed none (OST Test 3, the organizer, opened from its calendar). The spec (call-and-meeting-window.md, Pre-join structure) has Teams' rule: Auth.enableAccountSelectionOnPreMeetingJoin, meetings only, not ad hoc. Screenshot: meetx scratch shots/s8-teams-sched-1184x712.png.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When Teams shows the card is settled live on 26334: a scheduled meeting opened from Teams' calendar, from a link, as organizer and as invitee; Meet now
- [ ] #2 OST shows the account card in the same cases, with Teams' size, shadow, text and Change
- [ ] #3 The header under it (logo, heading, date line, cards) sits where Teams puts it, in the large and compact layouts
- [ ] #4 Side-by-side screenshots in the notes
<!-- AC:END -->
