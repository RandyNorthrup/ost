---
id: TASK-1103
title: A message in one chat doesn't read the whole chat list again
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-24T14:55:00Z'
updated_date: '2026-12-28T02:53:00Z'
labels:
  - performance
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Signed in as a test account with 511 conversations, OST read the whole chat list (13 pages) 6 times in 100 seconds of a live check on 2026-12-24 (0.6.5 build, linuxlt), and 11 times in 4 minutes in an earlier run the same day; that is about 80 to 140 requests, and the chat service answered 429 (throttled) around them.

What triggered each read, from OST's log (INFO lines):
- "chat push chats=1 new=0" (a push for our own sent or deleted message in a chat already listed), then "chat list read conversations=511 pages=13" and "chat list reloaded": 4 of the 6;
- "chat list read again for the names a hold left" after a 429 hold: 2 of the 6.

Teams desktop updates the one conversation a push names and doesn't read the list again for it. Belongs with TASK-1099 (opening a chat asks the server once).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A push for a message in a chat already in the list updates that chat's row without reading the chat list again (checked with a test of the push handling and in a live run's log)
- [ ] #2 A read again after a 429 hold asks only for what the hold left, not all pages
- [ ] #3 Teams desktop's behaviour for the same push is read and written down (requests seen on winpc), and OST matches it
- [ ] #4 main is checked for the same reads; the fix goes where they happen
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live capture 2026-12-26 17:05-17:11 UTC (@coverage-agent's slot runner s1103cap, linuxlt, OST as OST Test 3 in the three-member fixture chat; OST's own send and delete, ids from OST's answers, both proven gone after): after an own DELETE, OST reads the whole chat list every time; after an own SEND, only when a second Conversation push says Later.
- A1 (send): pushes Message (list_read None), Conversation (None), Conversation (Later); whole list read +4.4 s (321 chats, 9 pages), reloaded.
- B1 (delete): one Thread push (Later); whole list read +4.8 s (321 chats, 9 pages), reloaded.
- A2 (send): Message and Conversation, both None; no list read.
- B2 (delete): one Thread push (Later); whole list read +7.6 s (321 chats, 9 pages), reloaded.
- No push lines for other chats in any leg. The idle baseline wasn't proven (the runner opened the chat after it). What Teams desktop does on the same actions is the next capture (winpc).

Teams desktop, live capture 2026-12-27 15:27-15:33 UTC (@coverage-agent's slot runner s1103td, winpc, Teams 26334.1708.5530.6563 as OST Test 1, the three-member fixture chat open, every chat-service and CSA request of its pages and workers counted for 60 s after each action): Teams reads no chat list after its own send or delete.
- Idle for 60 s: no request.
- Own send (A1 and A2, the same): two POSTs to that chat's messages, the send itself (201) and one more 0.3 s and 0.2 s after it (201; its body wasn't recorded, so what it is isn't known); no list read, no other chat.
- Own delete (B1 and B2, the same): only the DELETE itself (200); nothing after it. About 1 s before it, as the message's menu opened, one GET of that chat's consumption horizons.
- Both messages read deleted in Teams after two restarts.
- Not measured: the push frames. The watch heard none in that run, because it took only sockets it had seen being opened and Teams had opened its push socket before. The counts above don't depend on it. What Teams does when somebody else sends or deletes is the next capture (s1103cd, 2026-12-28 02:20 UTC), with that repaired.

Teams desktop, somebody else's message, live capture 2026-12-28 02:21-02:25 UTC (@coverage-agent's slot runner s1103cd, winpc, Teams 26334.1708.5530.6563 as OST Test 1 with the three-member fixture chat open; OST Test 3 sent and deleted from OST on linuxlt; counted as in the capture before, now with the push frames): Teams reads no chat list for these pushes either.
- Idle for 60 s: no request, no push frame of that chat.
- Somebody else sends (C1): the push for the new message came 2.2 s after the send began, and two more for that chat followed (a second NewMessage after 0.7 s, a ConversationUpdate after 1.1 s; the second NewMessage named no message id). 0.8 s after the first came one PUT to that chat's own properties (200; which property wasn't recorded). Nothing else in 60 s: no list read, no other chat.
- Somebody else deletes (D1): one push, the message's update with its delete time, 1.5 s after the delete began. No request in 60 s.
- The message was read gone in OST by a new read, and in Teams after a restart.
- So Teams' side of #3 is known for own and others' messages in the chat that is open. Not measured: a chat that isn't open, and what the second POST of Teams' own send is. OST's side (#1, #2, #4) is still to do.
<!-- SECTION:NOTES:END -->
