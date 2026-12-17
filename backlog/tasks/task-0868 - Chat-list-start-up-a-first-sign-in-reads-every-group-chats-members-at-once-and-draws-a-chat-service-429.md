---
id: TASK-0868
title: >-
  Chat list start-up: a first sign-in reads every group chat's members at once
  and draws a chat-service 429
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-17T12:19:00Z'
updated_date: '2026-12-17T12:22:00Z'
labels:
  - bug
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/chat.rs
  - https://github.com/RandyNorthrup/ost/issues/671
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0849's measurement setup (2026-12-17 12:11 UTC, OST Test 2, a new profile on linuxlt): the first chat list read (284 conversations) was followed by 115 thread reads within a minute, the members of every group chat it lists (106: generated_titles reads untitled groups for their generated names and named groups for the go-to member line, TASK-0382), four at a time. The chat service answered 429 (a 9 s hold, then 136-144 s), so the open chat, reminders, settings and Saved failed for over two minutes: the same family as issue #671. Teams 26304 is measured at its own cold start (TASK-0849) for what it reads of named and untitled groups. Built so far: the reads go four at a time and a throttled one is asked again after a pause (generated_titles); kept names on disk spare later starts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Named group chats' members are not read at start; they are read when the chat is opened or its details are shown (and kept, as now, for the go-to member line)
- [ ] #2 Untitled group chats' members (for their generated names) are read through the chat-service gate a few at a time, the rows shown in the list first, after the names kept on disk, so a first sign-in can't send 100+ thread reads in a burst
- [ ] #3 A test counts the thread reads of a cold start with N untitled and M named group chats (none for the named ones, the untitled ones paced) and fails on the code before the fix
- [ ] #4 What Teams 26304 reads at its cold start for named and untitled groups is recorded in the task, and OST's pacing is no faster
<!-- AC:END -->
