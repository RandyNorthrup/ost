---
id: TASK-0432
title: 'Post view: no binding loop on its thread when it opens'
status: To Do
assignee: []
created_date: '2026-12-01T23:35:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in TASK-0421 (2026-12-01) and in logs back to at least 2026-11-23: opening a post view (PostThread: See details, the post window, a thread window) logs "QML PostThread: Binding loop detected for property \"thread\"". A binding loop means the property is re-evaluated while it is being evaluated, so its value can be stale or computed twice. Find the loop and remove it without changing what the view shows or does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Opening a post view (main window, post window, thread window) logs no binding loop for thread or any other PostThread property
- [ ] #2 The post view shows and behaves as before (post, replies, read marking, deep links, scheduled replies)
<!-- AC:END -->
