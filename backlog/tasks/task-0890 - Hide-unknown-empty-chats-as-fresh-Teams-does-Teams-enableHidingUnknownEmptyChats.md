---
id: TASK-0890
title: >-
  Hide unknown empty chats as fresh Teams does (Teams'
  enableHidingUnknownEmptyChats)
status: To Do
assignee: []
created_date: '2026-12-18T22:17:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured in TASK-0707's live run (2026-12-18 22:00-22:14 UTC, OST Test 2; OST main d715e6966, Teams desktop 26304 on testpc2, Teams web in a fresh Chrome profile on linuxlt). A fresh Teams (empty local store) does not list empty chats it never learned of: 9 chats Teams desktop lists bold from its own history (6 of the 'OST and OST Test 3' chats, the 805 chat, OST TEST 350 copy, OST meet now check 3) have no row in fresh Teams web, and OST group test is listed read there. OST lists all of them, as read. Teams' rule (enableHidingUnknownEmptyChats, see TASK-0707's notes of 2026-12-13): a chat whose only messages are control messages that don't make it known to you is hidden until something new happens in it. The cases measured on 2026-12-13: a TopicUpdate-only chat (OST empty chat test), a 1:1 @unq.gbl.spaces chat holding only your own Event/Call, and OST TEST 350 copy, whose newest is your own DeleteMember. TASK-0707's AC #3 (the Chats badge, OST 29 against fresh Teams' 27) may come from the same listing difference: first log the counted chats' ids with --chat-badge-check to find the two.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 --chat-badge-check logs the id and section of every chat a section's badge counts, so a count can be compared with Teams chat by chat
- [ ] #2 A chat Teams hides as unknown and empty is not listed in OST either, with a test per case: TopicUpdate-only, your own Event/Call, your own DeleteMember
- [ ] #3 A hidden chat is listed again, as in Teams, once a message from someone else comes in it
- [ ] #4 Re-measured against fresh Teams web and Teams desktop for OST Test 2: the same chats listed, and TASK-0707 AC #3's Chats badge the same as fresh Teams'
<!-- AC:END -->
