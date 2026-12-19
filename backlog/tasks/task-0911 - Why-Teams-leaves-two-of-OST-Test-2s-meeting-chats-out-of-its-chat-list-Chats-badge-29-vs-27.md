---
id: TASK-0911
title: >-
  Why Teams leaves two of OST Test 2's meeting chats out of its chat list (Chats
  badge 29 vs 27)
status: To Do
assignee: []
created_date: '2026-12-19T10:10:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies:
  - TASK-0890
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0890's live check on testpc2 (2026-12-19 07:41 UTC, OST Test 2): with TASK-0890's list rules in place, OST's Chats badge counted 29, and fresh Teams web's folded Chats showed 27 at the same moment. The two extras are meeting chats: "Meeting with OST Test 3" (19:meeting_NTRiZTg1NzAtOGNhNS00YjJhLWE4ODEtMzc2NjM4NDQwM2Fi@thread.v2) and "OST declined meeting check" (19:meeting_NzM5ZWFiMWYtZmFmOS00OWJjLTg0MDctNjgyZTQxNmRlODJh@thread.v2).

Evidence so far:
- Neither is a declined meeting. In OST Test 2's CSA clean sync the first has no userMeetingInfo, and the second has rsvpStatus "None". Only two other chats are Declined (of 180 the sync names: 5 "None", 173 with no userMeetingInfo).
- CSA's clean sync names both, so the source rule (chats only from the group-chats and non-recent-chats start-up reads) doesn't apply.
- Both have someone else's RichText last message and are unread in OST.
- The "OST declined meeting check" meeting was cancelled on 2026-12-10.

Candidates, from Teams 26334's chat list code (TASK-0890's findings):
- the cancelled meeting;
- the clear-history / retention horizon check in the list's inclusion filter (module 980214's o.lb, module 216480);
- the age limit (module 141703's tz: 28, 30*N or 360 days);
- the 26334 ECS mode for meeting chats;
- another meeting-chat rule elsewhere.

Bundle passes are read-only, from Teams' install on a test PC.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The rule that leaves these two chats out is found in Teams 26334's code (read-only), with its module and condition in the notes
- [ ] #2 OST applies the same rule, with a unit test for each condition it reads, or the notes say why it can't
- [ ] #3 Re-measured for OST Test 2: OST's Chats badge equals fresh Teams' at the same moment
<!-- AC:END -->
