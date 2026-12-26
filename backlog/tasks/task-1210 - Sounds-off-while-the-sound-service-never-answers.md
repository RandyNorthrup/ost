---
id: TASK-1210
title: Sounds off while the sound service never answers
status: To Do
assignee: []
created_date: '2026-12-26T12:25:00Z'
labels:
  - audio
  - start
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When Qt's audio device list stalls twice at start (TASK-1202), OST waits for the sound service. Instead OST could open with its sounds off: Qt Multimedia gated until the service answers, a line in Settings saying so, and its sounds back once it does. Main only, not a hotfix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the sound service not answering, OST opens its window with sounds off instead of waiting
- [ ] #2 Settings says why the sounds are off, and they come back without a restart once the service answers
- [ ] #3 A source test bans Qt Multimedia's use before the gate, with a drill that fails without it
<!-- AC:END -->
