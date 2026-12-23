---
id: TASK-1030
title: >-
  A channel post with files goes with its subject, headline, banner, reply
  setting and other channels
status: To Do
assignee: []
created_date: '2026-12-23T14:06:00Z'
labels:
  - compose
  - channels
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's files message (api::files::send_*) carries no post fields, so a new channel post with files can't have a subject, headline, announcement banner, reply setting or other channels: 0.6.4 says so at Send and sends nothing (TASK-1024). Teams posts them together. First measure what Teams sends for one (a post with a subject, a headline and banner, and a file; and one cross-posted), then send the same: the post fields on the files message, the banner picture uploaded first, as the outbox's post path does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured: what Teams sends for a post with a subject, an announcement banner (colour and picture) and a file, and one posted in other channels too
- [ ] #2 OST sends a post with files the same way, its fields kept, and Send no longer refuses it
- [ ] #3 A post with files that can't go comes back to its box whole (fields and files)
- [ ] #4 Tests and a red drill; checked live in a test team's channel
<!-- AC:END -->
