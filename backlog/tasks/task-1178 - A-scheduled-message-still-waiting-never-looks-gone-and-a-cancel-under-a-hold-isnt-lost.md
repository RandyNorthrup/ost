---
id: TASK-1178
title: >-
  A scheduled message still waiting never looks gone, and a cancel under a hold
  isn't lost
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T00:06:00Z'
updated_date: '2026-12-26T11:26:00Z'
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
- [x] #5 Tests with a held server reply and a 429, each red-drilled; live: a cancel under a hold
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1022): on main 23db13952, one commit: a scheduled message's cancel waits a hold out and asks again after a 429, as Teams' chat transport does (4 retries, max(Retry-After, 1 s doubling up to 300 s)); its DELETE goes without a body, its status logged at info; the row says Canceling…, Couldn't cancel or Sent before it could be canceled; a cancel still waiting is kept per profile and account and sent at the next start; a failed list read keeps the list, marked as maybe out of date, and another chat's list is never shown. As agreed for AC #2: an edit isn't queued (a refused edit comes back in its edit box, TASK-1001's way), and OST has no Send now on a scheduled row (an ordinary send goes through the outbox). Tests: scheduled_net_tests (a held reply, 429s, the body, 404/410), scheduled_cancels, the backend source tests and the QML tests tst_schedule_line and tst_scheduled_row_actions; 16 drills, g1 and g2 red at their own asserts, the rest in the PR. AC #5's live check (a cancel under a hold, Teams 26334 on testpc2, test-harness build with OST_HARNESS_HOLD) is still open.

Live 2026-12-26 (meetx cx1178, testpc2: OST Test 5's harness build a2724d957afa5e74 in WSL, Teams 26334 desktop as Test 5, chat OST TEST 1165). 08:45: A, B, C INVALID at their start (an older text of ours in Teams' box). 09:15 (tag c0915): T PASS (48:notes refuses to schedule: "This isn't available", which is Teams' answer too: its compose hook never offers Schedule message in 48:notes; OST TEST 1165 takes a message and its cancel, 200). A, OST side all as wanted: Delete under the 90 s hold, one DELETE (200) after 92 s, the row Canceling then gone, nothing arrived (the marker shown, the message not). B first verdict FAIL on two checks: Teams showed no scheduled row before the Delete, and "no kept cancel at start ... decision=Send"; judged again from the saved log with its colour codes stripped, the line is there (09:29:31.868 "kept cancel at start draft=1798277255482 decision=Send", then the DELETE at 09:29:32.063, status 200), so B's only FAIL is Teams' row; the rest held: the refused edit kept, held with the cancel (file 600), OST quit 22 s into the 120 s hold, the restart's at_start sent the DELETE, the edit nowhere, nothing arrived. C PASS: its time came in the 144 s hold, the list proved it sent, no DELETE, the row says sent, the message arrived. Open for #5: Teams showed none of OST's scheduled rows within 40-50 s (Teams 26334 takes drafts as messages of the 48:drafts stream, by push or at its sync, and never reads the drafts list), so "the row goes in Teams without a reload" wasn't seen; a short run reading it live, after reopening the chat and after a restart is booked.

Live 2026-12-26 11:00 (meetx cx1178 r6, tag c1100, testpc2: OST Test 5's harness build a2724d957afa5e74, Teams 26334 desktop as Test 5, chat OST TEST 1165; each message 12 min ahead). A PASS: Delete under a 90 s hold waited it out (95 s), one DELETE, the row gone in OST; Teams showed OST's scheduled row ('Sending on Saturday, Dec 26 at 3:15 AM') once the chat was left and opened again (74 s; not live within 40 s), and it went 4 s after the DELETE without a reload. B PASS: the refused edit kept and held with the cancel (file 600), OST quit in the 120 s hold, the restart's at_start sent the DELETE, the edit nowhere; Teams showed the row after reopening (45 s) and it went with the DELETE. Z PASS: after both times, nothing of A or B arrived (the marker shown). Clean-up CLEANUP-DONE: both scheduled confirmed gone from the server's list, the marker deleted and confirmed gone in Teams, no crash, Teams signed in as Test 5, testpc2 muted. #5 ticked: the tests (held reply, 429s) red-drilled as noted above, and the live cancel under a hold passed.

For the next person: Teams 26334 doesn't draw another client's scheduled message live (OST's, here): leaving the chat and opening it again shows it, and a cancel then takes it away at once. That's Teams' behaviour, not a fault in OST. Whether OST does better the other way (a message scheduled in Teams showing in OST without reopening the chat) wasn't read in these runs: not known.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A scheduled message still waiting never looks gone, and a cancel under the chat service's hold isn't lost (PR #1022, on main as f848ac8fa).

Changes:
- A cancel waits a hold out and asks again after a 429 as Teams' chat transport does (4 retries, each max(Retry-After, 1 s doubling up to 300 s)), through one helper (client::user_action); the wait ends at a quit, sign-out or another account, and nothing goes with another account's client.
- The DELETE goes without a body, as Teams'; its status is logged at info.
- The row says Canceling…, Couldn't cancel, or Sent before it could be canceled (when its time came during the wait and the drafts list proves it sent).
- A cancel still waiting is kept per profile and account and sent at the next start; a refused edit held with it comes back only if the cancel fails for good.
- A failed list read keeps the last list, marked as maybe out of date; another chat's list is never shown.
- As agreed for #2: an edit isn't queued (it comes back in its edit box, TASK-1001's way); OST has no Send now on a scheduled row.

Tests: scheduled_net_tests (a held reply, 429s, the body, 404/410), scheduled_cancels, the backend source tests, QML tst_schedule_line and tst_scheduled_row_actions; 16 red drills.

Live (2026-12-26, testpc2, Teams 26334 as OST Test 5): a cancel under a 90 s hold, and a cancel kept over a quit in a 120 s hold, both sent once and nothing arrived; a message whose time came in a hold was proved sent and not deleted. Teams shows another client's scheduled message only after the chat is reopened (its behaviour, not OST's).
<!-- SECTION:FINAL_SUMMARY:END -->
