---
id: TASK-1431
title: 'Tests: a sign-in that ends in one test no longer ends for the tests beside it'
status: In Progress
assignee:
  - '@tests-agent'
created_date: '2026-12-31T12:23:00Z'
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
- [ ] #1 A sign-out or a new sign-in in one test leaves the sign-in of the tests beside it as it is
- [ ] #2 two_settings_changed_at_once_are_both_saved passes beside a test that keeps signing out, and fails there without the change
- [ ] #3 The release build's code is unchanged
<!-- AC:END -->
