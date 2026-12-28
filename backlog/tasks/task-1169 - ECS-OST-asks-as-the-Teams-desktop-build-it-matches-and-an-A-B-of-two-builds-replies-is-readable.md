---
id: TASK-1169
title: >-
  ECS: OST asks as the Teams desktop build it matches, and an A/B of two builds'
  replies is readable
status: To Do
assignee: []
created_date: '2026-12-25T20:05:00Z'
updated_date: '2026-12-28T06:29:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The code for criteria 1 to 3 lies ready, unbuilt on today's main, on the local branch parked/task-ecs-identity (4516425c2c17190031cd23e980b2a716bba45312, 2026-12-22, one commit): src/api/ecs.rs (Identity with 26276 and 26334, PINNED, a cache file per identity), --ecs-identity=<name> for test-harness builds, and tools/testinfra/ecs/ecs_diff.py with its test. Looked at on 2026-12-28: main still asks as 26276; only desktop/src/main.rs conflicts.
What its A/B found (one test account, 2026-12-22): the answers for 26276 and 26334 differ in 140 settings, and OST read one of them, extensibility.baseTownhallAppEntityAllowlist (missing for 26334; a town hall's Manage apps card lists it), so it is pinned at the old answer's two apps. OST reads more settings since: compare again before the identity moves (criterion 4).
<!-- SECTION:NOTES:END -->
