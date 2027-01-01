---
id: TASK-1293
title: >-
  teams-cli logout removes the profile's account folder and state files as the
  desktop's sign-out does
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-27T07:20:00Z'
updated_date: '2027-01-01T07:38:00Z'
labels:
  - privacy
  - cli
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The desktop's sign-out removes the profile's account folder in the cache (<cache>/ost/accounts/<profile>: pasted pictures, clip recordings, caches) and its state files. `teams-cli logout` leaves that folder behind on the device. Both sign-outs should leave the same: one shared function, not a second list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 teams-cli logout removes the same account folder and the same state files as the desktop's sign-out, through one function both call (no second list)
- [x] #2 Logout refuses, or says so, when a running OST uses the profile
- [x] #3 A test signs out one profile and a second profile's folder and files stay untouched
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: both sign-outs call sign_out::remove_account (src/sign_out.rs); both_sign_outs_use_the_one_function fails when either names a file of its own. AC #2: logout claims the desktop's instance lock (src/instance.rs) and stops with nothing removed while OST runs in the profile; a_claim_finds_a_running_desktop_and_keeps_others_out and logout_is_refused_while_the_desktop_runs. AC #3: a_sign_out_removes_one_profiles_files_and_folder_only signs out one of two profiles and looks at every file of both; red in cloud run cov1222m's drill (the timelines an ended sign-in set aside left behind). Earlier drills: cloud run 1293a, six faults, each red at its own tests. An added account's profile folder stays after teams-cli logout, without its tokens. Not checked live.

A write of the kept name masking that the disk holds up for longer than the 5 s a sign-out, or another account's sign-in, waits can't bring the file back any more (Codex on #1732): each write carries a number the removal raises (identity_mask::remove_for_good). Tests: a_write_held_up_over_a_sign_out_doesnt_bring_the_masks_back, a_write_held_up_over_another_accounts_sign_in_doesnt_bring_the_masks_back, a_removal_waits_for_a_write_that_takes_the_files_place. The temporary file of a write that was cut short goes at a sign-out too.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
teams-cli logout and OST's own sign-out remove the same through one function in the engine: state files, kept timelines, recordings, pasted pictures, GIFs, opened documents (an edited one goes to Downloads first) and cached pictures. Logout refuses, with nothing removed, while OST runs with that account.
<!-- SECTION:FINAL_SUMMARY:END -->
