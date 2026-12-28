---
id: TASK-1238
title: >-
  Calls: answering when you're called into a running meeting ends the call at
  once
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-27T01:23:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When someone in a running meeting (a Meet now) adds you from its People pane, OST rings; answering ends the call 7 ms later ("answering a group call: joining its conversation thread=19:meeting_...@thread.v2", then "group call ended: Not a group chat"). Seen 2026-12-27 00:51 UTC with 0.6.8 (test1 in a Meet now in Teams desktop invites test5); main has the same code. The ringing invitation names the meeting's thread; group_thread_of (src/calling/incoming.rs) takes any 19:...@thread.v2, so answer_rung (desktop/src/backend_calling.rs) sends it to start_group_call, which refuses a 19:meeting_ thread (is_group_chat in src/calling/outgoing.rs). Teams' own callee joins the meeting in this case; how (groupChat.threadId plus messageId, the invitation's conversationController or joinUrl, or the attach and media answer as Teams Rooms does) is to be read from Teams' web bundle. A channel meeting (19:...@thread.tacv2) that rings you is the same question: group_thread_of leaves it out today, so what OST does there is to be found out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Answering a ringing invitation into a running meeting puts you in that meeting as Teams does: its call window, roster, and its lobby and consent rules; the invitation's end is not taken as our call's end
- [ ] #2 An invitation whose thread is a meeting's (19:meeting_..., also a channel meeting's @thread.tacv2) never goes to the group-chat call path; a test, red on the old code, holds this
- [ ] #3 What Teams' callee does with such an invitation (the coordinates it joins with) is written in the task's notes, with where it was read
- [ ] #4 Live: Teams calls OST into a Meet now from its People pane; OST answers and is in the meeting with sound both ways
<!-- AC:END -->
