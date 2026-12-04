---
id: TASK-0539
title: 'Live smoke test of PR #223''s lint fixes; OpenSSF silver/gold answers'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T20:03:00Z'
updated_date: '2026-12-04T20:03:00Z'
labels:
  - testing
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PR #223 (TASK-0526..0528) renamed duplicate QML ids, removed unused imports, renamed MeetingForm's recurrenceChanged property (it hid the recurrence change signal) and limited OneDrive/SharePoint Open in app to an allowlist of file types, none of it clicked through live. Check it in a release build of main against the commit before it, fix what regressed, and bring the OpenSSF page and form up to date (coding_standards_enforced, build_repeatable, input_validation, build_reproducible, crypto_used_network after TASK-0467).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The calendar, find, open-chat, keyed-update, menu-keys and flyouts harness checks print the same results on main as on the commit before #223, with no new QML warnings
- [ ] #2 A meeting with a weekly recurrence is created from MeetingForm and a change to its recurrence is sent and applied (then deleted)
- [ ] #3 Open in app opens an allowed OneDrive file type and refuses a disallowed one (.sh) with the message; the test file is deleted
- [ ] #4 The OpenSSF page and form answer coding_standards_enforced, build_repeatable, input_validation, build_reproducible and crypto_used_network with evidence
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Release harness builds of main and of 914312ba (before #223); run calendar, find, open-perf (open-chat), open-perf-keyed, menu-keys and flyouts on linuxlt as test2 and diff the results and QML warnings.
2. Recurrence: --cal-schedule with a weekly repeat, then --cal-repeat to change its days (Edit series), then delete.
3. Open in app: a harness (--open-in-app-test) on an allowed file and an uploaded .sh, deleted afterwards.
4. OpenSSF doc row for crypto_used_network; the form at bestpractices.dev.
<!-- SECTION:PLAN:END -->
