---
id: TASK-0822
title: >-
  teams-cli chat-with: start (or find) the 1:1 chat with someone, so test
  fixtures are scriptable
status: To Do
assignee: []
created_date: '2026-12-15T06:50:00Z'
labels:
  - cli
  - testing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A 1:1 chat between two accounts can't be made from a script today: sending to the 1:1 id (19:<oid>_<oid>@unq.gbl.spaces) returns 404 LocationLookupFailed until the thread exists, Graph POST /chats needs Chat.Create, which Teams' client tokens don't carry (403), and teams-cli has no command for the createThread call Teams and OST make (api::ensure_one_on_one_chat). Test fixtures (the test5/test6 chat for #579's notification checks, 2026-12-15) had to be made by hand in Teams on the web.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 teams-cli chat-with <upn or 8:orgid MRI> finds the 1:1 chat with that person or creates it as Teams does (ensure_one_on_one_chat), and prints its id
- [ ] #2 Running it again for the same person prints the same id and creates nothing
- [ ] #3 A person teams-cli can't resolve, or yourself, is refused with a clear message and a non-zero exit
- [ ] #4 A test covers the command against the chat service mock (created, found, refused)
<!-- AC:END -->
