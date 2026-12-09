---
id: TASK-0610
title: >-
  Chat list rows as Teams: draft and typing states, Followed charm,
  (External)/(SMS), channel type icons, General as team name, load error
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-09T02:57:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/chat-list-and-header.md §3, §5.1; docs/parity/teams-channels.md §4):
- A chat with only a local draft shows the preview "Draft" (chatList:chatList_draft_chat_preview) with a draft icon and its own menu (Open in new window, Discard); empty drafts are auto-discarded.
- Typing indicator in the row (enableSimpleCollabLeftRailTypingIndicator, live on).
- Followed charm on threads you follow.
- "(External)" / "(SMS)" label and trust indicator after the title.
- Private, shared and archived channel icons on channel rows.
- With enableSimpleCollabTeamNameOverGeneralChannel (live on) a General row shown alone (in a section) reads as the team name.
- When the list fails to load: "We ran into a problem getting your chats and channels." with Retry.

Gap items: docs/parity/gaps-chat-messages.md §A6 (load errors), §A7 (2), §A8 (4).

Built so far: rows with previews, time stamps, mute picture, unread dot and bold, meeting-in-progress sound-wave (ChatList.qml:1560-1760, TASK-0046); the channel type in the row tooltip (ChatList.qml:1528); drafts are known to the list (draftIds, Quick views ▸ Drafts).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A chat with only a draft shows "Draft" and Teams' draft icon, with Open in new window and Discard in its menu; an emptied draft drops the state
- [ ] #2 Someone typing shows in the row as in Teams
- [ ] #3 Followed and (External)/(SMS) charms show where Teams shows them
- [ ] #4 Private, shared and archived channels carry Teams' icons
- [ ] #5 A General channel in a section reads as its team's name
- [ ] #6 A failed list load shows Teams' message and Retry reloads it
- [ ] #7 Compared side by side with Teams desktop
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: declined meeting chats aren't hidden, and there's no 30 s temp-hoist for channels (ChatList.qml:476)
<!-- AC:END -->
