---
id: TASK-1031
title: >-
  A first sign-in waits minutes because OST counts each refused read as a new
  backoff step (0.6.4)
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-23T14:14:00Z'
updated_date: '2026-12-26T14:38:00Z'
labels:
  - 0.6.4
  - chat-service
  - throttle
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
0.6.3, fresh sign-in as OST Test 3 (2026-12-23 13:21 UTC): the chat list names its group chats by reading their members, four at a time. The chat service refused four reads at once (Retry-After 9 s). The chat gate counted each refusal as a new step of the backoff, so when the names retry 0.1 s after the 9 s refused again without a Retry-After, the gate held every chat-service call for 136-144 s (steps 5-8). The 113 thread requests in the log were mostly calls the gate refused locally (51 were sent). The names left unread stayed Unknown for the whole session: nothing read the list again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 One backoff step per hold: refusals answering calls sent before or during a running hold keep that hold step; a longer Retry-After during a hold still extends it
- [x] #2 The names reads stop while the gate holds longer than it waits out (2 s); names read so far are kept and the list is returned without waiting
- [x] #3 After such a hold the list is read once more a few seconds after the hold ends (once per hold, same sign-in), its names read one chunk of four a second
- [x] #4 Tests and red drills for both commits; CHANGELOG line
- [x] #5 Live on testpc1 (test3 fresh sign-in): no hold longer than the service asked or one step; the first chat loads within seconds
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Box run (2026-12-23): clippy --workspace --all-targets and -p ost-desktop --features test-harness clean (Mac mini, MacBook); teams-cli lib tests for gate/backoff/names/throttle/the chat list: 165 passed, 0 failed (linuxlt). New: client net_tests reads_refused_together_are_one_step_of_the_backoff (step 2 = 3 s, not step 5 = 136 s; a 60 s Retry-After during the hold still lengthens it); chat net_tests the_chat_list_as_teams_lists_it block 6 (12 untitled chats, the second four refused with a 4 s wait: 8 reads sent, the first four named, back within 2 s; a list read after the wait names the rest one chunk a second, nothing left). Red drills (linuxlt): one step per hold taken out -> the step test fails (client_net_tests.rs:774); the names' stop taken out -> block 6 fails (the list waited); the pacing taken out -> block 6 fails (the read after the hold under 1 s). The test is a block of the chat list test because that test's kept older slices are the process's. Live: testpc1, OST Test 3 fresh sign-in, 2026-12-23 22:25-22:55 UTC (with TASK-1029's retry in the binary).

Live on 0.6.4 (0dd4bd0df), testpc1, 2026-12-23 22:25 UTC, OST Test 3 fresh sign-in, chat opened by its link 3 s after the list: four member reads refused together with Retry-After 8 s held the gate 8 s once; one 429 right after drew one backoff step of 3 s; longest hold 8 s (0.6.3: 9 s then 136-144 s). List shown about 7 s after its first request; the open chat's first read refused locally during the hold, its retry at +6.1 s loaded it (read mark about 9 s after opening). The names left were read again at the hold's end + 5 s (3.8 s after the chat's retry), 22 thread reads four at a time about 1.2 s apart in 7 s, no new 429. Not covered: a message arriving during the run. PR #902 comment 8011381155.
On main (this merge-back): main's names design (TASK-0868) replaces AC #2/#3's pacing and re-read: named chats aren't read, untitled ones four at a time TITLE_READ_GAP apart, a long hold leaves the rest, the desktop's re-read is main's reload_chats_soon; the one step per hold (AC #1), teams-cli chats' and the TUI's read after a hold stay, on main's chat_names_left().

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #3 and #5 were met on v0.6.4 and their evidence is from there: they describe 0.6.4-0.6.7 (desktop/src/backend_chat.rs reload_chats_after_hold: one list read per hold, 5 s after it ends; src/api/chat.rs generated_titles one chunk of four a second; 7d7c4ebf2). Main does it differently since the merge-back of 0.6.4 (92881cff2, PR #936; main's names design, TASK-0868): when a list read leaves names (api::chat_names_left()), the desktop calls reload_chats_soon(false) (backend_chat.rs reload_chats, backend_qobject.rs start-up read); reload_chats() waits for the chat-service gate first and ListReadPlan (soon=false) puts the read at the later of the hold's end and 30 s after the last read began; names are paced TITLE_READ_GAP (500 ms) apart. The coordinator kept main's design (2026-12-25): no loss worth bringing the release's code back, and it avoids TASK-0849's read storms. The TUI's names_after_hold and teams-cli chats' read are on main as in 0.6.4. Main's desktop read is to be tested and checked live under TASK-0868.

2026-12-26, @coverage-agent: back to In Progress. The merge of 0.6.4 into main (6c23abc61) dropped part of this task's code there: the desktop's read of the chat list once after the hold (0.6.4's reload_chats_after_hold) gave way to a read after every list read that left names, waiting only for the gate, so it went out with the open chat's own retry at the hold's end; and block 6 of the_chat_list_as_teams_lists_it (the names' reads stop while the service asks for a longer wait, and the list comes back at once) was gone. The PR "Chat: put back what the 0.6.4 merge dropped" puts both back on main's TASK-0868 names code; Done again when it is merged.

2026-12-26, @coverage-agent: what holds it on main after the put-back: the_chat_list_as_teams_lists_it blocks 6 and 7 (#2: the reads stop while the gate holds over 2 s, by the reads made and the hold still running) and 15 (the names left are that sign-in's); the_names_a_hold_left_are_read_after_the_open_chats_retry (#3: once per hold, 5 s after it, after the open chat's retry, same sign-in). #3's pace is main's TASK-0868 pace since the merge of 0.6.4 (four at a time, TITLE_READ_GAP apart, stopping while a hold runs over 2 s), not 0.6.4's one chunk a second. #5's live run was 0.6.4's; it isn't repeated on main: a first sign-in during a hold can't be forced politely, so it stays by test. No CHANGELOG line: no release was cut from main after the merge (no tag contains 6c23abc61).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A first sign-in no longer waits minutes: chat reads the service refuses together count as one backoff step (src/api/client.rs chat_gate::note; client_net_tests::reads_refused_together_are_one_step_of_the_backoff), and name reads stop while a hold is over 2 s, keeping the names so far and returning the list without waiting (src/api/chat.rs, main's TASK-0868 code; chat_net_tests::the_chat_list_as_teams_lists_it).

#3 and #5 were met on v0.6.4 and their evidence is from there: they describe 0.6.4-0.6.7 (desktop/src/backend_chat.rs reload_chats_after_hold: one list read per hold, 5 s after it ends; src/api/chat.rs generated_titles one chunk of four a second; 7d7c4ebf2). Main does it differently since the merge-back of 0.6.4 (92881cff2, PR #936; main's names design, TASK-0868): when a list read leaves names (api::chat_names_left()), the desktop calls reload_chats_soon(false) (backend_chat.rs reload_chats, backend_qobject.rs start-up read); reload_chats() waits for the chat-service gate first and ListReadPlan (soon=false) puts the read at the later of the hold's end and 30 s after the last read began; names are paced TITLE_READ_GAP (500 ms) apart. The coordinator kept main's design (2026-12-25): no loss worth bringing the release's code back, and it avoids TASK-0849's read storms. The TUI's names_after_hold and teams-cli chats' read are on main as in 0.6.4. Main's desktop read is to be tested and checked live under TASK-0868.
<!-- SECTION:FINAL_SUMMARY:END -->
