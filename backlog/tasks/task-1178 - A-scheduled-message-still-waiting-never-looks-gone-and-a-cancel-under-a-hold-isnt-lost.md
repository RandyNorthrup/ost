---
id: TASK-1178
title: >-
  A scheduled message still waiting never looks gone, and a cancel under a hold
  isn't lost
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T00:06:00Z'
updated_date: '2026-12-26T04:49:00Z'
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
- [x] #1 load_scheduled keeps the last list until the server answers; on an error it keeps it and says the list may be out of date; another chat's list is never shown
- [x] #2 A cancel refused by a hold (429) is sent once the hold ends; meanwhile the row says it is being cancelled; if its send time comes first, or the cancel fails for good, the row says so clearly (not only the status line). The same for Send now and an edit. Teams' own retry policy (its bundle) read first and followed
- [x] #3 The cancel's DELETE goes out without a body, as Teams'
- [x] #4 The call's result (status, no content) is logged at info
- [ ] #5 Tests with a held server reply and a 429, each red-drilled; live: a cancel under a hold
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1022): on main 23db13952, one commit: a scheduled message's cancel waits a hold out and asks again after a 429, as Teams' chat transport does (4 retries, max(Retry-After, 1 s doubling up to 300 s)); its DELETE goes without a body, its status logged at info; the row says Canceling…, Couldn't cancel or Sent before it could be canceled; a cancel still waiting is kept per profile and account and sent at the next start; a failed list read keeps the list, marked as maybe out of date, and another chat's list is never shown. As agreed for AC #2: an edit isn't queued (a refused edit comes back in its edit box, TASK-1001's way), and OST has no Send now on a scheduled row (an ordinary send goes through the outbox). Tests: scheduled_net_tests (a held reply, 429s, the body, 404/410), scheduled_cancels, the backend source tests and the QML tests tst_schedule_line and tst_scheduled_row_actions; 16 drills, g1 and g2 red at their own asserts, the rest in the PR. AC #5's live check (a cancel under a hold, Teams 26334 on testpc2, test-harness build with OST_HARNESS_HOLD) is still open.
<!-- SECTION:NOTES:END -->
