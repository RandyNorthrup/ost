---
id: TASK-0811
title: >-
  Urgent messages notify again every 2 minutes for 20 minutes until read, as
  Teams
status: To Do
assignee: []
created_date: '2026-12-14T08:19:00Z'
labels:
  - parity
  - desktop
  - notifications
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams sends an urgent message as a notification that repeats every 2 minutes for 20 minutes until it is read (the compose option says "Recipients notified every 2 min for 20 min"; docs/spec/message-types.md). Live on 2026-12-14 (testpc2, OST main 84a114fc9 as test2, test3 sending an urgent message at 07:58:01 UTC), OST notified once (notify_bus) and never again: nothing at 2, 4 or 6 minutes. Teams desktop's repeat couldn't be watched that time (its push had stalled until a restart, and its toasts are its own window, not Windows notifications): the toasts page (about:blank?entityType=toasts) over CDP is the place to watch it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An unread urgent message from someone else notifies again every 2 minutes, at most 10 times, as Teams desktop does (read from its bundles and watched on its toasts page)
- [ ] #2 Reading the message (opening the chat on any device) stops the repeats in OST and Teams alike
- [ ] #3 The repeats follow the notification settings (Do not disturb lets urgent through; Mute all with urgent allowed)
<!-- AC:END -->
