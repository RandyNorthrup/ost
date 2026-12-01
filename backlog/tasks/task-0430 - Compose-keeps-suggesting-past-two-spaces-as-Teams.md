---
id: TASK-0430
title: 'Compose: @ keeps suggesting past two spaces as Teams'
status: To Do
assignee: []
created_date: '2026-12-01T22:26:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0428 (2026-12-01, Teams desktop 26304 on winpc, OST Test Team > OST test channel). Teams still suggests OST test channel 2 for "@OST test channel 2" (three spaces). OST's @ stops suggesting after two spaces (ComposeBox.checkMention: at most 40 characters and two spaces), so that query shows nothing. Find the rule Teams 26304 uses for when an @ query ends (its words, length and spaces) and follow it.

Built so far: the @ query rule from the first @mentions work (39540cdb): ends at a line break, after 40 characters or a third space.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Typing a team, channel, tag or person name with three or more words after @ suggests it as Teams does, checked side by side
- [ ] #2 The @ query ends where Teams' ends it
<!-- AC:END -->
