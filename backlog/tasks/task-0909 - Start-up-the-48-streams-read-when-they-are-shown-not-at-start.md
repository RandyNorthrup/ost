---
id: TASK-0909
title: 'Start-up: the 48: streams read when they are shown, not at start'
status: To Do
assignee: []
created_date: '2026-12-19T10:01:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/quick_views.rs
  - src/api/activity.rs
  - desktop/src/backend_chat.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's AC run (2026-12-19 09:25 UTC): OST's start read 48:saved, 48:threads, 48:mentions, 48:reminders and 48:notifications (and the notifications conversation's properties), Teams 26334's start none of them. Before changing it: how Teams fills the Activity badge and the Quick views counts at start without reading those streams (its bundle), so OST's badges and counts don't go blank or late. Target with the other start-up tasks (the older list slices kept, and the coverage agent's TASK-0902): start-up requests no higher than Teams', idle 0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' source for the Activity badge and the Quick views counts at start is found in its bundle and written in the task (with the module)
- [ ] #2 OST's start reads no 48: stream that Teams' start doesn't; each is read when its view is shown, or kept up to date from pushes
- [ ] #3 The Activity badge and the Quick views counts show at start as in Teams (not blank, not later), checked side by side
- [ ] #4 A test or coverage flow counts the start's stream reads
<!-- AC:END -->
