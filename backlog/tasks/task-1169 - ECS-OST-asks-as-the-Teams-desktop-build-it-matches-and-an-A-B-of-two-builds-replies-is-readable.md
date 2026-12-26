---
id: TASK-1169
title: >-
  ECS: OST asks as the Teams desktop build it matches, and an A/B of two builds'
  replies is readable
status: To Do
assignee: []
created_date: '2026-12-25T20:05:00Z'
labels:
  - ecs
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's ECS request names a Teams desktop build in four filters (desktopVersion, experienceBuild, browserVersion, osVersion); OST still asks as 26276 (winpc, 2026-11-09) while the reference is 26334. A newer build's reply can switch on features OST hasn't built, so the switch needs an A/B first and a way to hold such settings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The request's build is one named identity (26276, 26334), and OST asks as the one it matches
- [ ] #2 A test-harness run can ask as another identity (refused by release builds), keeping that reply in its own cache, and a tool lists the settings the two replies disagree on (keys only)
- [ ] #3 Settings a newer identity switches on that OST hasn't built are held at the built value (a pin list), with a test
- [ ] #4 The A/B of 26276 against 26334 is read and its differences written in the notes before OST's identity moves
<!-- AC:END -->
