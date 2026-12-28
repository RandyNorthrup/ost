---
id: TASK-1353
title: >-
  Picking an app without setup in a channel's meeting adds no tab, so nobody
  else in the meeting gets the app
status: To Do
assignee: []
created_date: '2026-12-27T21:31:00Z'
labels:
  - desktop
  - meetings
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code and in Teams 26334's on 2026-12-27, not seen live. In a channel's meeting OST opens such an app's own page in the side panel and leaves it at that. Teams adds the app's tab to the meeting first: for a channel's meeting it posts to {mt}/beta/meetings/{id}/tabs, where id is the base64 of "0#{thread}#{messageId}", the channel's thread and the meeting post's message. So with OST the others in the meeting don't get the app, and its button is gone once the call window is closed.

For a chat's meeting or call this is TASK-1092 (POST {mt}/beta/chats/{thread}/tabs). A channel with an old @thread.skype id is a channel here too.

First to find out live: the request's body and answer for a channel's meeting, and where Teams reads that meeting's tabs again afterwards.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams sends and reads for a pick in a channel's meeting is in the notes, seen live (methods, paths and field names only)
- [ ] #2 In a channel's meeting, picking an app that needs no setup adds its tab as Teams does and opens it in the side panel; Teams shows the same tab to the others
- [ ] #3 A tab the meeting already has without setup is opened and not added a second time
- [ ] #4 Tests for both, each red without the change
<!-- AC:END -->
