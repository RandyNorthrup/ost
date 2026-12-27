---
id: TASK-1238
title: >-
  Calls: answering when you're called into a running meeting ends the call at
  once
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-27T01:23:00Z'
updated_date: '2026-12-27T06:03:00Z'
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
- [x] #2 An invitation whose thread is a meeting's (19:meeting_..., also a channel meeting's @thread.tacv2) never goes to the group-chat call path; a test, red on the old code, holds this
- [x] #3 What Teams' callee does with such an invitation (the coordinates it joins with) is written in the task's notes, with where it was read
- [ ] #4 Live: Teams calls OST into a Meet now from its People pane; OST answers and is in the meeting with sound both ways
- [ ] #5 An answered meeting call follows the meeting's lobby and recording-consent rules as a placed or joined one does (recording consent: TASK-1200's answered-call consent on main)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What Teams' callee does with an invitation into a running meeting (read in Teams' web calling bundle, its calling-platform chunk, 2026-12-26):
- acknowledge() sets the call type from the invitation, setCallType(isMultiParty ? 2 : 1), then sends the attach.
- The attach carries additionalActions: [{ name: "join", url: conversationInvitation.conversationController }]; the media answer to the meeting's offer then goes out as in a 1:1 call.
- Nothing there branches on groupChat.threadId: no group-chat join.

OST's attach already sends that body and its answer already answers a meeting processor's offer, so the fix is the routing: group_thread() names group chats only (outgoing::is_group_chat); meeting_thread() names the meeting's thread (19:meeting_...@thread.v2, or a channel meeting's @thread.tacv2) and the desktop gives the answered call the meeting's window.

Evidence (cloud run at 8373ae782, rebased unchanged as c0a7cafda): CI's test command 4735 teams-cli and 1197 ost-desktop tests passed, 0 failed; both clippy commands 0. Drill D1 (the old routing: the is_group_chat filter taken out) turned all three new tests red at their own asserts; D2 (the desktop's meeting mirror emptied) turned only the backend test red.

Open for AC #5: the lobby list (refresh_lobby asks only the placed call's lobby_request), the meeting capability (apply_capability only on the placed call) and join-time checks (enforceConsentToJoin, captcha: only on the join path) don't reach an answered call. Recording consent for answered calls comes with TASK-1200's port to main.

Built so far (#1131): the routing fix and its three tests, rebased onto aa9513c17 unchanged (fcb27f8da); run p1238c at 9cdd135f0: cargo check engine, desktop, workspace and audio-only 0, both clippy commands 0, the three tests' modules 6 and 76 passed, 0 failed. Left: the live leg (AC #4, Sunday's slot) and AC #5.
<!-- SECTION:NOTES:END -->
