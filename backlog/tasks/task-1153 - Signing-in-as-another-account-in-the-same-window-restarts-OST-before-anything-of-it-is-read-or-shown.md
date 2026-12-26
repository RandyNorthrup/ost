---
id: TASK-1153
title: >-
  Signing in as another account in the same window restarts OST before anything
  of it is read or shown
status: To Do
assignee: []
created_date: '2026-12-25T13:50:00Z'
updated_date: '2026-12-26T06:55:00Z'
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
- [ ] #1 At most one such restart per start
- [ ] #2 A call in progress is ended properly (hung up, devices released) before the restart
- [ ] #3 The new account's sign-in is stored before the restart, so the restarted OST starts signed in as it; without a keyring the behaviour is stated and tested (signed in again from the stored config, or asked to sign in)
- [ ] #4 The earlier account's drafts and unsent messages stay with it and never reach the new account, on disk or through roaming
- [ ] #5 After the restart no push event, pop-out, calendar entry, call list entry, person or file of the earlier account is shown
- [ ] #6 When a sign-in completes for an account that isn't the push socket's own (both known and the same), OST restarts itself, as Sign out does, right after the state kept for another account is gone and before anything of the new account is read or shown
- [ ] #7 Only a completed sign-in restarts, never a load, so it cannot loop; the same person signing in again (work, guest or personal account) is known and the same on both sides and never restarts or ends a call
- [ ] #8 From a refusal or an ended session until the same account signs in again, the running push socket's events are dropped (nothing of them is notified on the sign-in screen)
- [ ] #9 Tests cover the identity rows (same account again: no restart; another, or unknown on either side: restart; no socket yet: none), the dropped pushes in both directions, at most one restart, and the order at both sign-in completions
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- After a policy refusal with a call up, a second ring still comes through (call waiting): while a call is up its call events are taken, rings included. Agreed as the rule (coordinator, 2026-12-25).

Must be in the same release as TASK-0909's #976 (coordinator, 2026-12-26): never a release with one without the other. #976 leaves another account's remaining views (the main window's rows from feeds the backend doesn't empty, NewChat in place, the calendar's form in place, a clip being recorded) to this restart: backend_kept_start's what_the_main_window_keeps_goes_with_the_restart lists them. The restart decides by the account the window was last loaded for (refresh records it), not by the push socket, so it also comes when the socket never started (the_account_shown_decides_whether_the_push_socket_started_or_not).
<!-- SECTION:NOTES:END -->
