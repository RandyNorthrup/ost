---
id: TASK-1282
title: >-
  Pre-join: Phone audio doesn't stay at "Checking for dial-in info…" when the
  meeting ends the preheated call first
status: To Do
assignee: []
created_date: '2026-12-27T05:39:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The pre-join learns from its preheated call whether the meeting offers Phone audio, or decides 15 s after it opened from what is known by then. When the preheated call ends before that (the meeting ended it), preheat_for_prejoin (desktop/src/backend.rs) takes it out of the slot, and from then on its own check says the pre-join isn't this call's any more: the decision after 15 s is made but never told, and Phone audio stays disabled with "Checking for dial-in info…" until the window closes. A preheat that couldn't be placed is told (its place in the slot stays). Found by reading while TASK-0943.07 moved these decisions; not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When the preheated call ends before Phone audio is decided, the open pre-join is told the decision at the latest when the wait is over, from the details known by then, as after a preheat that couldn't be placed
- [ ] #2 What Teams' pre-join shows in this case is read in its code first and named in the notes; where it differs from the line above, OST does as Teams
- [ ] #3 A pre-join that was closed, opened again or for another meeting, and a call Join now took, still hear nothing from the ended call
- [ ] #4 A test of each, with a red drill
<!-- AC:END -->
