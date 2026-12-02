---
id: TASK-0450
title: 'Post view: a call row''s time says Yesterday or the day, as Teams'
status: To Do
assignee: []
created_date: '2026-12-02T09:48:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0442/TASK-0448 (2026-12-02). In a post's thread, Teams 26304 (winpc, ost-test1, TASK-0420's post in OST test channel, a 588 wide post window) writes yesterday's call rows as "Yesterday 9:23 AM   Meeting started" and "Yesterday 2:20 PM   Meeting ended: 31s", the day as its reply headers write it. OST's post view and thread windows write only the time ("9:23 AM   Meeting started"): PostThread's call row uses theme.time, not the conversation stamp its reply headers use.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A call row in the post view and thread windows writes its day as Teams does (Yesterday, a weekday or a date before the time), checked side by side
<!-- AC:END -->
