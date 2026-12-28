---
id: TASK-1330
title: >-
  An announcement loses its pasted pictures' references when it has a banner
  picture, and its Loop component's card with any banner
status: To Do
assignee: []
created_date: '2026-12-27T17:49:00Z'
labels:
  - desktop
  - channels
  - compose
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not run; 0.6.9 has it too (post_body, src/api/outbox.rs).

- A banner picture's media store id takes the place of the whole amsreferences list, so the pictures pasted into the post's text are no longer in it. Teams lists every picture a message uses there; what a recipient sees without them wasn't tested.
- A banner's card takes the place of the whole cards list, so a Loop component in the same post loses its card, while its place in the text stays.

First to find out: whether Teams' own composer lets a person put a Loop component into an announcement, and what it sends then.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An announcement with a banner picture and pasted pictures lists all of them in its amsreferences, as Teams does
- [ ] #2 An announcement with a Loop component goes as Teams sends it, or the box says before sending that the two don't go together, as Teams does (seen in Teams first)
- [ ] #3 Tests for both, each red without the fix
<!-- AC:END -->
