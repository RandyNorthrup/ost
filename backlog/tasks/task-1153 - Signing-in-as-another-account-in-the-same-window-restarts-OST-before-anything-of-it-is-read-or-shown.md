---
id: TASK-1153
title: >-
  Signing in as another account in the same window restarts OST before anything
  of it is read or shown
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-25T13:50:00Z'
updated_date: '2026-12-26T08:27:00Z'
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
- [ ] #7 A sign-in, or a load with another account stored, restarts at most once per process, so it cannot loop; the same person signing in again (work, guest or personal account) is known and the same on both sides and never restarts or ends a call, and an answer of 'the same account again' never restarts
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

Built so far (#1036): proven by tests: #1 (the_restart_is_once_per_process), #6 (the order at both completions and in refresh: the_restart_comes_after_the_forgetting_and_before_the_load; the_account_shown_decides_whether_the_push_socket_started_or_not), #8 (a_policy_refusal_drops_the_sockets_pushes_until_the_same_account_signs_in, while_dropped_only_a_running_calls_events_go_on), #9 (the identity rows, the dropped pushes, once per process, the order). Open: #2 (the restart hangs up a running call and waits 3 s, but nothing tests that it hangs up or releases the devices); #3 (no test for starting without a keyring); #4 (seal_drafts_for_sign_in covers the files on disk, but not roaming); #5 (needs a live check after the restart). #7 now says a load with another account stored restarts too (the account the window was loaded for counts); it cannot loop because the restart is once per process and the new process starts with no record.
<!-- SECTION:NOTES:END -->
