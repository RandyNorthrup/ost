---
id: TASK-0431
title: >-
  Channels: the post view lists a reply Meet Now's Meeting started rows in the
  thread as Teams
status: To Do
assignee: []
created_date: '2026-12-01T23:35:00Z'
labels:
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0424 (2026-12-01). When a reply's Meet Now starts a meeting in a post's thread, Teams desktop's post view lists the call's "Meeting started" rows among the replies, where they came. OST's post view (PostThread: the main window's See details, the post window, thread windows) drops every started call event from the replies and folds it into the post, so the meeting's start never shows in the thread. Match Teams, checked side by side.

Built so far: PostThread draws a call's end as Teams' row ("Meeting ended: {length}", the video glyph, the Attendance card for the organizer) and treats a channel meeting's own post (a call start as root) as the meeting post. Conversation.qml draws a meeting chat's "Meeting started" row (TASK-0400).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A reply Meet Now's Meeting started row shows in the post view's thread where it came, drawn as Teams draws it (glyph, time, text, sizes), checked side by side with Teams desktop
- [ ] #2 A channel meeting's own post (its call start as root) still shows as the meeting post, with no extra start row for it
- [ ] #3 The meeting's Meeting ended row and Attendance card are unchanged
- [ ] #4 The test meeting is ended and its test post deleted afterwards
<!-- AC:END -->
