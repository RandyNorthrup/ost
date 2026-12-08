---
id: TASK-0588
title: >-
  Meeting chats stay in the chat list after opening them from search; sender
  presence in group and meeting chats (GitHub #283)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-07T21:03:00Z'
updated_date: '2026-12-07T21:42:00Z'
labels:
  - chat-list
  - meetings
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/issues/283
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub #283 (0.4.2): a meeting chat opened from global search shows in the chat list only while it is open and leaves the list when another chat is opened; meeting chats show no presence. Teams keeps such a chat under the Chats page, puts each sender's presence on their message picture in group and meeting chats, and lists town hall / webinar event groups (backrooms) although they have no meetingChatPolicy.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A chat opened from below the Chats page (search, link, notification) stays under the page after another chat is opened, several in the order opened, as Teams desktop does (checked on testpc1)
- [x] #2 Group and meeting chats show each sender's presence on their message picture, kept current, as Teams does
- [x] #3 Event and planning group chats (backrooms) with no meetingChatPolicy are listed, not taken for breakout rooms
- [x] #4 Regression tests cover the paging rule and the backroom rule; chat list performance unchanged
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams on testpc1 (ost-test1): open older meeting chats by link, switch chats, record what the list keeps
2. chat_page.js paging (kept chats opened below the page) + node tests
3. unlisted(): backrooms are not breakout rooms; unit tests
4. Conversation.qml: sender presence for group/meeting chats via loadPresences
5. Build on a test PC, live check in OST, PR
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams desktop on testpc1 (ost-test1): three older meeting chats opened by msteams: link one after the other stayed under the 20-chat page, in open order (513, Q16, 506), after switching to "OST group test". OST kept only the open one: the #283 symptom.
- Teams shows presence on message pictures in group chats (OST Test 1, Workflows bot Available); OST had it only for the 1:1 peer.
- chatsvc data (OST Test 2): town hall / webinar event groups ("Quarterly all-hands", meetingChatType backroom) have no meetingChatPolicy, so OST took them for breakout rooms; Teams lists them (spec, Teams web 2026-11-29). CSA sync marks real breakouts with meetingInformation.scenario breakoutRoom.
- Not changed: meeting chats you left stay unlisted (no Teams evidence either way); chats absent from the chat service list (a Graph-scheduled meeting the invitee never joined was absent from both OST and Teams) are not hoisted.
- Live: --chatlist-parity-test as OST Test 2 on linuxlt: opened-below afterPage = [TASK-0490 slow lobby, OST TEST 512 yuv video] after switching to OST TEST 284; --chat-shot of OST perf chat 18 and OST group test shows presence on OST Test 1 and Workflows.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chats opened from below the Chats page stay listed (GitHub #283), sender presence in group/meeting chats, event groups listed.

- desktop/qml/chat_page.js: page() appends chats opened from below the page in open order (Teams selectedIdHint behavior, checked on testpc1); ChatList records them on currentId change and clears them on a new filter.
- Conversation.qml: each sender's presence on message pictures (people presence map + roster, asked once per sender via loadPresences; bots Available).
- api::chat::unlisted: a backroom (event/planning group) without meetingChatPolicy is not a breakout room.
- Tests: desktop/tests/chat_page.test.mjs, unlisted unit tests; harness --chatlist-parity-test logs opened-below and sender-presence.
<!-- SECTION:FINAL_SUMMARY:END -->
