---
id: TASK-0781
title: >-
  Solo Meet now: the meeting chat pane shows the chat and its compose box at
  once, as Teams 26334
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-13T19:38:00Z'
updated_date: '2026-12-17T07:03:00Z'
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
- [x] #1 Teams 26334's solo Meet now chat is recorded live: whether the pane shows the compose box at once, and where the thread id comes from
- [x] #2 OST's meeting chat pane in a solo Meet now shows the meeting chat and its compose box as Teams does, and a message typed there is sent to the meeting chat (checked from Teams)
- [x] #3 The cause is named in the notes, with a test that fails without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Code reading (2026-12-13 19:40 UTC, main a73c5623d):
- OST's Meet now (calendarAction "meetNow": api::calendar::meet_now) is Teams' own request: POST {middle tier}/beta/me/calendarEvents/privateMeeting/schedulingService/create {meetingType "MeetNow", unhideChatThread true}. It creates the meeting and its chat thread up front; the join link names the thread (19:meeting_…@thread.v2), so calling::set_call_thread_id has it from the join.
- The pane's Conversation binds chatBackend.currentChatId and currentChatName. The meeting chat is selected only by CallWindow's openChat() signal (Main.qml onOpenChat: chatBackend.selectChat(callThreadId, callPeer)). The bar's Chat button runs `side = "chat"; openChat()`; onThreadIdChanged re-runs openChat() when the thread id arrives while the pane is open.
- The 19:33 run set callWindow.side = "chat" over RC without openChat(), with the thread id already set, so nothing selected the chat. That alone explains the empty pane. Next: a live check through the bar's Chat button (runControl "ChatButton"): does the pane show the meeting chat and compose at once, and does a message reach the meeting chat as Teams sees it?
- Teams 26334 (test2 alone in a Meet now, s15 17:31 and s16 19:23-19:28 UTC): its pane shows the "Meeting started" row and the compose box at once.

- Found while checking every path that opens the chat pane: CallWindow's ChatBubble had `onOpenChat: win.side = "chat"` without openChat(). Clicking a meeting chat bubble (someone else's message while the pane is closed) opened the pane on whatever chat the main window had selected, or on "Select a chat to start messaging" if none, not the meeting chat. Same defect as the RC shortcut. Teams opens the call's chat. Fixed: the bubble selects the Everyone tab, opens the pane and runs openChat().
- The other openers are fine: the bar's Chat button and the lobby Chat call openChat(); the transfer consult (Main.qml) opens the person's chat with openChatWith() first.
- desktop/tests/meeting_chat_open.test.mjs: every line in CallWindow.qml that opens the chat pane must also call openChat(); the bubble opens Everyone; onThreadIdChanged re-selects; Main.qml's openChat selects callThreadId for a meeting; the pane follows chatBackend.currentChatId. Without the fix it fails 2 of 5 and names CallWindow.qml:3800.
- Live check (window 2026-12-14 01:50-02:20 UTC):
  - OST test3 solo Meet now, Chat through runControl("ChatButton"): the pane should show the meeting chat and compose at once.
  - Send a test message; test2 opens the link in Teams and sees it.
  - Then test2 posts while OST's pane is closed, and clicking OST's bubble should open the meeting chat.

- Live, 2026-12-14 01:50-02:14 UTC, three runs. testpc2 WSL, integration harness build with this change's QML (rq4: rq2 plus the bubble fix) through OST_QML_DIR, QML disk cache off, ost-test3, solo Meet now, 1008x712:
  - Notes ("48:notes") selected in the main window first.
  - The bar's Chat button (callWindow.runControl("ChatButton")): within 5 s the pane's chatId equals callThreadId, its chatName is set, and the compose box shows. "OST meet now chat check (test accounts only)" was sent and shows in the pane (all three runs).
  - The chat bubble's openChat() (its click handler), with Notes selected and the pane closed: the pane opens on the meeting chat, Everyone tab (all three runs).
- Not yet checked from Teams. test2 opened OST's join link (the short https://teams.microsoft.com/meet/<id>?p= form, as msteams:/meet/...) in Teams 26334 and pressed Join now. Teams stayed on its "Meeting join | Microsoft Teams meeting" page (probably the lobby, the organizer's OST not admitting) and never reached the meeting. So the message as Teams sees it and a visible bubble are left for the next window.

- Checked from Teams, s30, 2026-12-17 06:55-07:01 UTC.
  - Setup: testpc2 WSL, integration harness build with this change's QML (rq4) through OST_QML_DIR, ost-test3 in a solo Meet now at 1008x712. Teams desktop on testpc2 as ost-test2, on 26304.1215.5447.8183 (the version on every PC since 2026-12-15 per agent-rules.md; this run did not log it).
  - OST's Chat button opened the meeting chat (the pane's chatId equals callThreadId and its name is set). test2 then opened the passcode-free meetup-join link, built from the call's thread id and OST's organizer id, and joined directly (default lobby).
  - With Teams' meeting chat open, OST sent "OST meet now chat check (test accounts only)" from its pane, and Teams showed it. Teams shows a member only the chat history from their join, so a message sent before test2 joined can't be checked this way.
  - With Notes selected in OST's main window and its pane closed, test2 posted "OST bubble check (test accounts only)" from Teams. OST's bubble showed it after 6 s. Clicking it opened the meeting chat on the Everyone tab, with both messages (meetx scratch shots/s30-ost-bubble.png and s30-ost-bubble-open.png).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A solo Meet now's chat pane works as Teams': the bar's Chat button shows the meeting chat and its compose box at once, and messages reach Teams. The empty pane first seen came from opening the pane over RC without openChat(). The same defect was real in the chat bubble: clicking a meeting chat bubble opened whatever chat the main window had selected. The bubble now opens the meeting chat on the Everyone tab. desktop/tests/meeting_chat_open.test.mjs guards every opener. Checked live from Teams 26304 on 2026-12-17.
<!-- SECTION:FINAL_SUMMARY:END -->
