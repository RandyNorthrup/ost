---
id: TASK-0798
title: >-
  Chat list: an empty meeting chat of a cancelled draft event shows in OST but
  not in Teams
status: To Do
assignee: []
created_date: '2026-12-14T02:09:00Z'
labels:
  - desktop
  - parity
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's chat list shows a chat that Teams doesn't: the meeting chat of a draft webinar that was created and cancelled without any message.

Evidence (OST Test 6, 2026-12-13): on 22:55 UTC the lint-debt agent created a draft webinar "OST lint-debt a11y check (draft, delete)" in Teams web's Events app (to preview its Register dialog, TASK-0790) and cancelled it at about 22:58 (Manage then showed no drafts). At 02:02 UTC OST (a harness build of #547 under WSLg on testpc1, signed in as OST Test 6) listed a chat "OST lint-debt a11y check (…" under Chats, with OST Test 6 (You) in Favorites. At 02:09 UTC Teams web for the same account listed no such chat: Chats is empty, Teams and channels has only Secure Coast Network Solutions. Teams' search for "OST lint-debt a11y" finds only the event's Loop notes ("OST lint-debt a11y check (draft, delete).loop, Created by OST Test 6"), no chat, and the chat service calls Teams web made on load included no conversation with that topic. The chat's id wasn't captured (OST's profile was cleared after the check); OST's harness can read it from the chat list with the account signed in.

Not yet known: which property Teams hides it by (a meeting chat with no messages, the cancelled event, or a thread property); Teams' bundle wasn't read for it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST lists exactly the chats Teams lists for the same account: an empty meeting chat of a cancelled (draft) event is hidden as Teams hides it (checked against Teams)
- [ ] #2 The rule Teams uses is named in the code from Teams' own data or code
- [ ] #3 A test covers a hidden and a listed meeting chat
<!-- AC:END -->
