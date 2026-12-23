---
id: TASK-1036
title: 'Reproducible build: find out why the AppImage step alone takes 47-54 minutes'
status: In Progress
assignee:
  - '@test-infra'
created_date: '2026-12-23T17:41:00Z'
updated_date: '2026-12-23T23:30:00Z'
labels:
  - technical
  - ci
  - packaging
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In reproducible.yml each build job now takes 100-108 minutes of its 120 (#899 and #900 on 2026-12-23; release/0.6.4 raised it to 150 for the release). The AppImage step alone took 47-54 minutes in the last three successful runs (10:50-11:25, 15:42-16:29, 16:38-17:30 UTC), against about 20 minutes for the .deb before it. A timeout there costs two hours of a release morning.

Find where the time goes (compile with no cache, linuxdeploy/plugin steps, FFmpeg, compression), and bring it down, or say why it has to be so and set the limit with room on main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The AppImage step's time in reproducible.yml is broken down by phase from a real run's log, and written in this task
- [ ] #2 Either the step is made faster with the reason measured, or main's limit is set with at least 30 minutes of room over the slowest of five runs, with the reason in a comment
<!-- AC:END -->
