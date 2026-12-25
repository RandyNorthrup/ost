---
id: TASK-1132
title: A refused option in an ordinary meeting's Apply is said, as Teams says it
status: To Do
assignee: []
created_date: '2026-12-25T03:03:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In an ordinary meeting (not one whose options OST set at creation), an option the options service refuses on Apply goes back to its old value in the dialog without a word: the answer's unconfirmed names are used only for a meeting whose picks OST answered. First find out what Teams shows there, by capturing its meeting options page's save handler or by refusing an option live with a policy on our test tenant; then do the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' behaviour on a refused option at Apply noted, with the Teams version it was seen on
- [ ] #2 OST names the refused option, or does what Teams does
- [ ] #3 One test with the service's single refusal, with a red drill
<!-- AC:END -->
