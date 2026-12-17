---
id: TASK-0838
title: >-
  Log the silent sign-in renewal's start and outcome where default logs show
  them
status: To Do
assignee: []
created_date: '2026-12-15T16:04:00Z'
labels:
  - desktop
  - auth
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live 2026-12-15 16:00 UTC (testpc1, profile shellt1, its browser sign-in's 24-hour refresh token ended): OST renewed the sign-in silently in its web view within about 27 s of launch, but the default log (WARN and up) shows only 'The sign-in ended (its refresh token was refused): signed out'. The renewal's 'renewing the sign-in silently' line is INFO, so the default log never says the renewal ran or how it ended. Next time one of the agents' profiles expires naturally, record the window during the renewal (a few frames) to show whether the sign-in page flashes, and note it here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The silent renewal's start and its outcome (renewed, or the sign-in page needed, with the reason) are logged once each at a level the default log shows
- [ ] #2 A unit test covers the outcome line for both results
- [ ] #3 The next natural expiry of a test profile is recorded (a few frames of the window during the renewal), and whether the sign-in page flashes is noted here
<!-- AC:END -->
