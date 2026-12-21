---
id: TASK-0894
title: >-
  Unmute or resurface a meeting chat when you send, join, are mentioned or
  unmute it, as Teams does
status: In Progress
assignee: []
created_date: '2026-12-19T02:32:00Z'
updated_date: '2026-12-21T05:25:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies:
  - TASK-0890
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334.1703 answers four things you do in a meeting chat by writing two of the chat's properties: alerts "true" (unmuted) and lastMeetingUnhideTime (now, only when it isn't set yet), which lists a declined meeting's chat again. Read from Teams' shared worker; notes in ~/.local/share/ost-remaining/teams26334-send-unmute-notes.txt (laptop).

- Send (sendMessageInConv's autoEnableConversationAlerts, awaited before the message is posted, when enableMeetingChatAutoUnmute is on; not in a comment-stream thread): a chat whose alerts say nothing is unmuted when its RSVP mode and your meeting-chat notification settings muted it by default. v2 and v2Declined: your RSVP's switch is off (a declined meeting's chat only in v2Declined); v1: an Accepted meeting's when its value is "Mute until I join or send a message", Tentative or no response by that value, never Declined or Follow; legacy: meetingChatNotification is that value. A declined meeting's chat with no lastMeetingUnhideTime gets it, in every mode.
- Join (the call's first Connected state, unless the meeting has live chat or you joined anonymously: autoEnableMeetingConversationAlerts): the same, except that v1 also unmutes Declined and Follow meetings' chats, and the unhide doesn't depend on alerts.
- @mention (activity type mentionInChat, when enableMCRSVPMentionUnhidesDeclinedChat is on: every such item in the feed at start and each new one): a hidden declined meeting's chat gets lastMeetingUnhideTime.
- Menu unmute (setChatConversationMuteStatus): a declined meeting's chat with no lastMeetingUnhideTime gets it.

OST hides declined meetings' chats and mutes meeting chats as Teams does, but writes neither property: a chat you reply to from OST stays hidden or muted in OST and in Teams, where Teams alone would bring it back.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Sending in a meeting chat unmutes it by its RSVP mode and your meeting-chat notification settings when its alerts say nothing, and resurfaces a declined meeting's chat (lastMeetingUnhideTime, only when not set), before the message is posted, as Teams does; OST lists and counts the chat at once
- [ ] #2 Joining a meeting does the same for its chat, with Teams' join rules (v1 also unmutes Declined and Follow meetings' chats; the unhide whatever alerts says)
- [ ] #3 An @mention of you (mentionInChat) in a hidden declined meeting's chat resurfaces it, when Teams' flag for it is on
- [ ] #4 Unmuting a declined meeting's chat from its menu resurfaces it when it has no lastMeetingUnhideTime
- [ ] #5 Tests for each rule and path, and a live check against Teams desktop for a test-account meeting: the chat listed again and the Chats badge moving the same in OST and in Teams
<!-- AC:END -->
