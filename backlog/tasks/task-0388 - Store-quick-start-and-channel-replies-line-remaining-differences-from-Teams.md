---
id: TASK-0388
title: 'Store quick start and channel replies line: remaining differences from Teams'
status: To Do
assignee: []
created_date: '2026-11-29T18:44:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups left by PR #90 and #92: Teams mixes suggestions from its local chat store into quick-start search (e.g. 'Just me' adds 'Customer feedback'); the Preferred badge and an app's preferred section order aren't built; on one older channel post Teams names 'from you' while OST names 'from you and OST Test 2'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Quick-start search adds the same local suggestions Teams does for the same account
- [ ] #2 Apps with a preferred section order or Preferred badge show them as Teams does (checked with an app that has one)
- [ ] #3 The replies line names the same people as Teams on every post in OST Test Team > General
<!-- AC:END -->
