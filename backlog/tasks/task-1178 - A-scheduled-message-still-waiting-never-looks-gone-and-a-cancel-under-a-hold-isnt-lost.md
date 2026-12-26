---
id: TASK-1178
title: >-
  A scheduled message still waiting never looks gone, and a cancel under a hold
  isn't lost
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T00:06:00Z'
updated_date: '2026-12-26T00:10:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen live on 2026-12-25 (Teams 26334.1708.5530.6563 on testpc2, OST Test 5, a group chat of test accounts). OST's log had "chat service throttled (...): holding calls for 180000 ms" at 23:57:41, so every chat-service call until 00:00:41 was refused locally by chat_gate::admit. A cancel of a scheduled message at 23:59:50 never reached the server: its failure went to the status line only. The fresh list right after it read empty, because load_scheduled (desktop/src/backend_chat.rs) sets the list to "[]" before the server answers and leaves it at "[]" on an error. So OST showed the message as gone while it still waited to be sent, and Teams desktop still showed it at 00:00:57, correctly. The members call at 00:00:02 got HTTP 429 as well. The cancel's DELETE also carries a JSON body "null" (src/api/scheduled.rs, cancel), where Teams' own DELETE v1/users/ME/drafts/{id} has none. The flaw is in released versions too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 load_scheduled keeps the last list until the server answers; on an error it keeps it and says the list may be out of date; another chat's list is never shown
- [ ] #2 A cancel refused by a hold (429) is sent once the hold ends; meanwhile the row says it is being cancelled; if its send time comes first, or the cancel fails for good, the row says so clearly (not only the status line). The same for Send now and an edit. Teams' own retry policy (its bundle) read first and followed
- [ ] #3 The cancel's DELETE goes out without a body, as Teams'
- [ ] #4 The call's result (status, no content) is logged at info
- [ ] #5 Tests with a held server reply and a 429, each red-drilled; live: a cancel under a hold
<!-- AC:END -->
