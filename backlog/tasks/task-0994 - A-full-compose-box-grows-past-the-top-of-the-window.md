---
id: TASK-0994
title: A full compose box grows past the top of the window
status: To Do
assignee: []
created_date: '2026-12-22T14:57:00Z'
labels:
  - compose
  - main
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Only the text is capped (textMaxH 252, scrolled inside). The clip card, file chips, quote, pictures and cloud cards stack around it with no limit, so with a clip, a picture and a cloud card the box grows past the top of a 1000x720 window: its Urgent, schedule and quote can only be reached by zooming out (0.6.2 live check C4, testpc1: c4-a-full.png, c4-2a-zoom2.png). Old: the same in 0.6.1. Teams caps the box and scrolls its content inside.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The box never grows past the space above it in the window: its content scrolls inside, at the cap Teams 26334 uses (from its bundle or measured)
- [ ] #2 Everything in it (header lines, quote, files, clip, pictures, cloud cards, text) can be reached by scrolling the box, with the mouse wheel and from the keyboard
- [ ] #3 The caret stays in view while typing at the end of a scrolled box
- [ ] #4 A QML test at 1000x720 with a clip, a picture, a cloud card and a quote fails if the box is taller than its cap, with its red drill
<!-- AC:END -->
