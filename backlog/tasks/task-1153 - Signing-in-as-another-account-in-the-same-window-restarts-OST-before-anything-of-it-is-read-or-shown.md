---
id: TASK-1153
title: >-
  Signing in as another account in the same window restarts OST before anything
  of it is read or shown
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-25T13:50:00Z'
updated_date: '2027-01-01T01:36:00Z'
labels:
  - security
  - accounts
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a sign-in completes for another account than the one the window last loaded (a refused account, then someone else signs in in its place, or a silent renewal that comes back as another account), the process keeps things that belong to the account before. The push socket (started once per process) stays connected with the earlier account and keeps publishing its events into the new account's window until it drops, and its re-registration takes the current account's token. Pop-out chat windows, the calendar, the calls list, people and files views also keep the earlier account's content. #976 clears the main window's list, open chat, Activity feed and badge, and seals drafts, but it cannot reach every part that is made once per process. Sign out already restarts OST to start clean; a change of account should do the same.

The fault needs a refused account or an expired sign-in, then another account in the same window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 At most one such restart per start
- [ ] #2 A call in progress is ended properly (hung up, devices released) before the restart
- [ ] #3 The new account's sign-in is stored before the restart, so the restarted OST starts signed in as it; without a keyring the behaviour is stated and tested (signed in again from the stored config, or asked to sign in)
- [ ] #4 The earlier account's drafts and unsent messages stay with it and never reach the new account, on disk or through roaming
- [ ] #5 After the restart no push event, pop-out, calendar entry, call list entry, person or file of the earlier account is shown
- [x] #6 When a sign-in completes for an account that isn't the push socket's own (both known and the same), OST restarts itself, as Sign out does, right after the state kept for another account is gone and before anything of the new account is read or shown
- [ ] #7 Only a completed sign-in restarts, never a load, so it cannot loop; the same person signing in again (work, guest or personal account) is known and the same on both sides and never restarts or ends a call
- [x] #8 From a refusal or an ended session until the same account signs in again, the running push socket's events are dropped (nothing of them is notified on the sign-in screen)
- [x] #9 Tests cover the identity rows (same account again: no restart; another, or unknown on either side: restart; no socket yet: none), the dropped pushes in both directions, at most one restart, and the order at both sign-in completions
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Roaming (#4): read which drafts go out to the server between another account's sign-in and the restart; none of the account before may go with the new account's token. 2. Tests (#2, #3): the restart hangs up a running call and lets go of the microphone, camera and share before it ends; a start without a keyring after the restart doesn't loop, brings the sign-in window, and leaves the account before's draft files as they were. 3. Live (#5): one slot after the restart, test3 then test5.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- After a policy refusal with a call up, a second ring still comes through (call waiting): while a call is up its call events are taken, rings included. Agreed as the rule (coordinator, 2026-12-25).

Must be in the same release as TASK-0909's #976 (coordinator, 2026-12-26): never a release with one without the other. #976 leaves another account's remaining views (the main window's rows from feeds the backend doesn't empty, NewChat in place, the calendar's form in place, a clip being recorded) to this restart: backend_kept_start's what_the_main_window_keeps_goes_with_the_restart lists them. The restart decides by the account the window was last loaded for (refresh records it), not by the push socket, so it also comes when the socket never started (the_account_shown_decides_whether_the_push_socket_started_or_not).

Built so far (#1036): proven by tests: #1 (the_restart_is_once_per_process), #6 (the order at both completions and in refresh: the_restart_comes_after_the_forgetting_and_before_the_load; the_account_shown_decides_whether_the_push_socket_started_or_not), #8 (a_policy_refusal_drops_the_sockets_pushes_until_the_same_account_signs_in, while_dropped_only_a_running_calls_events_go_on), #9 (the identity rows, the dropped pushes, once per process, the order). Open: #2 (the restart hangs up a running call and waits 3 s, but nothing tests that it hangs up or releases the devices); #3 (no test for starting without a keyring); #4 (seal_drafts_for_sign_in covers the files on disk, but not roaming); #5 (needs a live check after the restart). #7 now says a load with another account stored restarts too (the account the window was loaded for counts); it cannot loop because the restart is once per process and the new process starts with no record.

(The ticks and the note above were on main from c569bddfd and went with c2b196e25's edit; put back here, 2026-12-26.)

Built so far (#1051): #4's roaming part: a roamed draft's request goes only with its own account's sign-in, asked after every wait, last before the request; a drafts list is read and taken in only while the window's account is signed in (backend_chat_roam_account_tests, four drills). With seal_drafts_for_sign_in for the files, the drafts of #4 are covered; #4 stays open until the unsent messages (the outbox) are read for the same rule. A draft that never roamed still goes only at its next change (its own task).

Built for #2 (2026-12-27): every way out of OST, this restart included, ends at the event loop's return in main.rs, and one step there (desktop/src/call_teardown.rs) ends every call of the process: our devices first, then each leg's leave with its call's own account's token, at most 3 seconds. An invitation is never declined.
Evidence: desktop/src/call_teardown_tests.rs. CI's whole test set on a branch of the fork: 6106 passed, 0 failed; six faults put in one at a time, each red only in the tests of its rule (the leave by the stored sign-in instead of the call's own, one held call left out, a way out without the step, the devices not first, no wait for a placement's cancel, a real decline). Rebased onto main bed765d0e, cloud run td1153a: the exit's, the restart's and the call slot's 53 tests passed, clippy clean.
#2 stays open until a live check (a call quit, one still ringing, one shown with one held, SIGTERM, each seen from the other side) is read. The one booked for 2026-12-27, 18:20 UTC was cancelled; it gets a new slot.

Codex on #1170 (2026-12-27), right: the pre-join's call (its preheat) was the one placement that didn't hold the exit's guard. An exit while it was still being placed sent its cancel and didn't wait for it. Now the guard is held from before the preheat is known to the call slot until its call is in the slot or its cancel is out; also by each task that leaves a preheated call (the pre-join closed and OST quit right after) and by Join now's task that takes it over, and each leave is counted before the slot is let go. Tests: call_teardown_tests.rs an_exit_waits_for_the_pre_joins_call_to_be_left (the exit's wait goes on until the leave's task is through) and the_pre_joins_call_holds_the_exits_guard (the source: where each guard is taken and let go).

Codex on #1170 again (2026-12-27), right: a consult still being placed didn't hold the guard either. The same was true of every task that had taken a call out of the slot to leave it (Leave or End consult just before Quit, a call handed over, a meeting moved out of): the exit found the slot empty and went on, and the hang-up could be lost. A guard that each task has to remember was the wrong shape, so each call now counts itself: src/calling/open_calls.rs, a field in OutgoingCall, ActiveCall and KeptConversation, and a guard at the start of a placement, an answer, a conversation kept and Join with an ID. The count goes down when the call's object goes, which is once its leave is answered; the exit waits for zero, still 3 seconds at most. Also new: the exit withdraws a call being placed because ours was transferred, and waits for a decline clicked just before Quit.
Tests: open_calls_tests.rs; in the engine a_call_counts_until_its_leave_is_answered and the placement's, the answer's, the kept conversation's and Join with an ID's own tests; in call_teardown_tests.rs an_exit_waits_for_a_call_a_task_is_leaving, the_moments_without_a_call_hold_the_exits_guard and an_exit_withdraws_a_consult_and_a_transfer_being_placed.

Built so far (#1170): #2's code and tests. Every way out of OST, this restart included, ends every call of the process at the event loop's return, each with its own account's token, waits until no call counts itself any more, 3 seconds at most, and releases the devices first. After the review: the whole test set in a cloud container, 6585 ran and 0 failed, clippy clean, and the faults put in one at a time red exactly where written down before (cloud runs t1170b to t1170e; t1170d also caught that the rebase had put another block before the calls' end, corrected). Open: #2's live check (a call quit, one still ringing, one shown with one held, SIGTERM, each seen from the other side in Teams), planned for 2026-12-29. #3, #4, #5 and #7 as noted above.

Rebased on main (2026-12-28), which has #1139 and closes the pre-join in a new way: that now takes its events for a left call's at once and starts the leave with its call, so the leave's task needs no guard of its own: the call counts itself until its leave is answered. an_exit_waits_for_the_pre_joins_call_to_be_left, which asked about that guard, is gone; an_exit_waits_for_a_preheated_call_whose_minute_is_over goes through the same leave, over the test server. The meeting OST answers (#1139) counts from its answer like every other.

#2 and #5 not checked live: needs OST signed in to a test account. Both stay open. The code and the tests for #2 are on main (#1170).
<!-- SECTION:NOTES:END -->
