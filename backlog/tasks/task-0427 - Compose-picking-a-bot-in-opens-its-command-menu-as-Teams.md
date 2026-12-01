---
id: TASK-0427
title: 'Compose: picking a bot in @ opens its command menu as Teams'
status: To Do
assignee: []
created_date: '2026-12-01T20:44:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0422 (2026-12-01, Teams desktop 26304 on winpc, OST test channel). After picking "Forms for Microsoft Teams" in a channel's @, Teams opens the bot's command suggestions over the box ("Your question? Option1, Option2 / Example: What color do you like? Red, Green", "Help / Get quick answers and advanced tips"): getAtMentionResultsProvider with the bot id (In, the bot's commandLists for the scope, its Settings item when it has a configuration). OST inserts the mention and stops.

Built so far: the bot rows and their mention (TASK-0422).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Picking a bot in a channel's or chat's @ opens its commands as Teams lists them, checked side by side
- [ ] #2 Picking a command puts its text after the mention as Teams does
<!-- AC:END -->
