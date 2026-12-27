---
id: TASK-1289
title: 'Calendar: the channel Meetings pane''s feedback thumbs do what they say'
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-27T06:14:00Z'
labels:
  - calendar
  - accessibility
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A channel's Meetings pane ends with "Send feedback" and a thumbs up and a thumbs down (ChannelMeetingsPane.qml). They tell a screen reader they are buttons ("This was helpful", "Didn't help") but do nothing on a click or a key: found by TASK-0857's keyboard round k. Find in chat's pane has the same pair and sends them through the backend's requestFeedback. Teams' own pair in the Meetings pane is to be read first: what it sends or opens.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams 26334's Meetings pane thumbs do on a click and by keyboard is read once and written in the task
- [ ] #2 OST's two thumbs do the same (or, if Teams' send nothing OST can send, they aren't buttons to a screen reader and take no Tab stop), with a test and a red drill
<!-- AC:END -->
