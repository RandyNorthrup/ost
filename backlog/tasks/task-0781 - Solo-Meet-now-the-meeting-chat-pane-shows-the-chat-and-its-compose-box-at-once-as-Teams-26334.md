---
id: TASK-0781
title: >-
  Solo Meet now: the meeting chat pane shows the chat and its compose box at
  once, as Teams 26334
status: In Progress
assignee:
  - '@claude-meetx'
created_date: '2026-12-13T19:38:00Z'
updated_date: '2026-12-13T19:40:00Z'
labels:
  - calls
  - meetings
  - chat
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Starting a Meet now in OST and opening Chat before anyone else joins leaves the meeting chat pane on 'Select a chat to start messaging' with no compose box: the pane's Conversation gets no chatName/chatId (testpc2 WSL, integration harness build, ost-test3, 2026-12-13 19:33-19:35 UTC, still empty after 65 s). Typing in a Meet now's chat before anyone joins is a normal flow. Check what Teams 26334 does for a solo Meet now (whether the meeting chat thread exists at once and the pane shows the compose box; which request creates or returns the thread id), then find why OST's pane stays empty (the thread id never arriving, a missing create or join of the chat thread, or a timing issue) and fix it to match.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's solo Meet now chat is recorded live: whether the pane shows the compose box at once, and where the thread id comes from
- [ ] #2 OST's meeting chat pane in a solo Meet now shows the meeting chat and its compose box as Teams does, and a message typed there is sent to the meeting chat (checked from Teams)
- [ ] #3 The cause is named in the notes, with a test that fails without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Code reading (2026-12-13 19:40 UTC, main a73c5623d):
- OST's Meet now (calendarAction "meetNow": api::calendar::meet_now) is Teams' own request: POST {middle tier}/beta/me/calendarEvents/privateMeeting/schedulingService/create {meetingType "MeetNow", unhideChatThread true}. It creates the meeting and its chat thread up front; the join link names the thread (19:meeting_…@thread.v2), so calling::set_call_thread_id has it from the join.
- The pane's Conversation binds chatBackend.currentChatId and currentChatName. The meeting chat is selected only by CallWindow's openChat() signal (Main.qml onOpenChat: chatBackend.selectChat(callThreadId, callPeer)). The bar's Chat button runs `side = "chat"; openChat()`; onThreadIdChanged re-runs openChat() when the thread id arrives while the pane is open.
- The 19:33 run set callWindow.side = "chat" over RC without openChat(), with the thread id already set, so nothing selected the chat. That alone explains the empty pane. Next: a live check through the bar's Chat button (runControl "ChatButton"): does the pane show the meeting chat and compose at once, and does a message reach the meeting chat as Teams sees it?
- Teams 26334 (test2 alone in a Meet now, s15 17:31 and s16 19:23-19:28 UTC): its pane shows the "Meeting started" row and the compose box at once.
<!-- SECTION:NOTES:END -->
