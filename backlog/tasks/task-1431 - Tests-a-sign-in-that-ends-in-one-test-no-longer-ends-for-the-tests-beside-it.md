---
id: TASK-1431
title: 'Tests: a sign-in that ends in one test no longer ends for the tests beside it'
status: Done
assignee:
  - '@tests-agent'
created_date: '2026-12-31T12:23:00Z'
updated_date: '2026-12-31T15:15:00Z'
labels:
  - bug
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
two_settings_changed_at_once_are_both_saved (TASK-1371) failed in two full runs of the engine's tests on a build machine with "the sign-in has ended", and passed nearly alone. The number that tells one sign-in from the next (SESSION in src/auth/oauth.rs) is one for the whole process. In the tests each signed-in test has a configuration of its own, but this number was everybody's: a test that signs out or signs somebody in ended the sign-in of every test running beside it. It can turn main red by chance. OST itself has one sign-in a process and isn't affected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A sign-out or a new sign-in in one test leaves the sign-in of the tests beside it as it is
- [x] #2 two_settings_changed_at_once_are_both_saved passes beside a test that keeps signing out, and fails there without the change
- [x] #3 The release build's code is unchanged
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find every test that moves the sign-in's number.
2. In test builds, give a test's sign-in a session of its own, kept with its configuration.
3. A test for two sign-ins side by side; the failing test beside one that keeps signing out, before and after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests only, 31 December 2026.
- #1: a test's sign-in (MockServer::sign_in) has a session of its own beside its configuration, in config's test_config, shared with the tasks the test's renewals run in. SESSION in src/auth/oauth.rs gives that one in test builds, and the process's where no test signed in. The tests that move it are the sign-out during a renewal in oauth_to_its_save_net_tests.rs and those that sign somebody in with commit_sign_in or finish_browser_sign_in. New test a_sign_in_that_ends_in_one_test_goes_on_in_another; with one session for the process it fails.
- #2: two_settings_changed_at_once_are_both_saved beside a_sign_out_during_a_dropped_renewal_wins going round 60 times: with one session for the process it failed in 5 of 5 runs, each time with "the sign-in has ended"; with a session a test it passed in 5 of 5.
- #3: read in the diff: every added line is for test builds alone (cfg test or the test-support feature). The one other change makes the type Session visible inside the crate.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A test that signs out, or signs somebody in, no longer ends the sign-in of the tests running beside it. That could make a full run red by chance, as it did twice on a build machine.
<!-- SECTION:FINAL_SUMMARY:END -->
