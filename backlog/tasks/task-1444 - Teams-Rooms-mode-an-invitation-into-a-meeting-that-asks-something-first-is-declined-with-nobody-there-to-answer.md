---
id: TASK-1444
title: >-
  Teams Rooms mode: an invitation into a meeting that asks something first is
  declined with nobody there to answer
status: To Do
assignee: []
created_date: '2026-12-31T20:45:00Z'
labels:
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 'answer meetings by itself' on, a room console declines a ring into a meeting that asks for recording consent or a check before it lets anyone in, or whose video is protected, and opens the Join page (since #1131). Nobody stands at the console, so the room never joins. What Teams Rooms does there has to be read first: Teams' own documentation says that Teams Rooms supports watermarks and that Direct Guest Join is audio-only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams Rooms does with an invitation into a meeting that asks for recording consent, into one with a check, and into one with protected video is written in the notes, with where it was read
- [ ] #2 OST's room console does the same in each of the three, or shows on its screen why it isn't in the meeting
<!-- AC:END -->
