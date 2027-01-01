---
id: TASK-0875
title: >-
  Legacy @thread.skype channels after #404: the cosmetic checks, and the channel
  meeting and Loop paths
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-17T15:54:00Z'
updated_date: '2026-12-27T18:27:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
#404 shows a listed legacy @thread.skype channel in Teams as a channel: its posts, replies, thread and pop-out windows, tabs, cross-posts, cloud files, Files search, notifications and the windows that open it. These checks still take @thread.tacv2 ids only. Lines are as of main 492fbe9e6 (2026-12-21), re-pinned from #404's head ee8767a23; every check is still there.

Cosmetic (a count, label, filter or format):
- desktop/qml/ComposeBox.qml:3103: Copilot's rewrite context says Chat
- desktop/qml/ComposeBox.qml:3198: an edit's attach menu is a chat's
- desktop/qml/DraftsView.qml:19: its drafts listed under Chats
- desktop/qml/Main.qml:1064: the title bar's history label is the chat name, not Team > Channel
- desktop/qml/Main.qml:3174, 3177: unread mentions counted under Chat
- desktop/qml/Main.qml:3292: an activity banner not marked as a channel's
- desktop/qml/MentionsView.qml:56: mentions listed and labelled as a chat's
- src/api/quick_views.rs:94, 188, 415: Saved and Followed items labelled as a chat's
- desktop/src/backend.rs:7599: the new chat form's channel search order
- desktop/src/backend.rs:10773: is_chat_id takes it for a chat
- desktop/src/backend_chat.rs:5236, 5262: its typing indicator shows
- desktop/src/backend_chat.rs:7328: its roster loads
- desktop/src/backend_chat.rs:8103: Copy link gives a chat's link
- desktop/src/backend_qobject.rs:3768: a window's chatMembers allowed
- desktop/src/backend_app_host.rs:1977: a meeting's tabs (the chat-tab race was handled in #404)

Functional, held back until a legacy-channel fixture can be checked live against Teams:
- Channel meetings: desktop/src/backend_calling.rs:10474, 10490 (Meet now, held back in the header and the reply box); src/calling/outgoing.rs:5387 (MeetingLink::parse), 5852 (start_channel_meeting); src/calling/signaling.rs:1673; src/api/meeting_options.rs:72; src/api/calendar.rs:2155, 5304; desktop/qml/CallWindow.qml:1417, 1434; desktop/qml/MeetingRecapsView.qml:370.
- Loop: desktop/qml/ComposeBox.qml:2871 (the Loop button reads chat settings) and src/api/loop_page.rs:414 (a compose Loop component goes to OneDrive's chat files, not the channel's folder).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cosmetic checks listed treat a listed legacy channel as a channel (counts, labels, filters, link format, typing, roster), with tests where the logic can be tested
- [ ] #2 With a legacy-channel fixture: Meet now, joining from a meeting post, meeting options and the calendar page work for a legacy channel's meeting, checked live against Teams desktop, and Meet now is no longer held back
- [ ] #3 With the fixture: a compose Loop component in a legacy channel goes to the channel's folder, as Teams does, checked live
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: #1, in this pull request. Every place asks the one teams list the app has (chatBackend.teamsJson; the engine its own copy of the same answer). Until that list is there an old channel is taken for a chat, as before; the QML places change over by themselves when it comes. A listed channel only: an @thread.skype id no team lists stays a chat in each of these places.

Two of the listed places stay as they were, on purpose:
- is_chat_id: the backend doesn't load a channel in a chat's window. With the teams list in it, the sends of such a window that is already open would be refused.
- A meeting's tabs (tabs_load_into for the call window): the call window asks with the channel's plain id for an old channel's meeting, whose post it doesn't know (#2), and would get no apps at all.

Two more had the same fault and are in: a card's answer went out as a new post, not into its post's thread; and a small old channel's read positions were asked for, as in a chat.

The opposite case, a group chat with an old id that no team lists, isn't listed at all; that has a task of its own.

#2 and #3 need a team with an old channel, live.
<!-- SECTION:NOTES:END -->
