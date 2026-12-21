---
id: TASK-0894
title: >-
  Unhide a declined meeting's chat when you send, unmute or join, as Teams does
  (lastMeetingUnhideTime)
status: To Do
assignee: []
created_date: '2026-12-19T02:32:00Z'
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
Teams 26334.1703 hides a meeting chat whose meetingInfo rsvpStatus is Declined (its v1/v2 RSVP modes) until the chat's lastMeetingUnhideTime is later than its history-hidden time; someone else's message doesn't bring it back. Teams sets lastMeetingUnhideTime (setConversationProperty, Date.now(), only when it isn't set yet) when you send a message in the chat (sendMessageInConv, 'UnhideDeclinedMeeting'), unmute it (setMuteChat), join the meeting ('MeetingJoinUnhideDeclinedConversation'), or the decline's own unmute action runs. OST hides such chats as Teams does (TASK-0890) but doesn't set the property: a user who replies from OST to a declined meeting's chat leaves it hidden in both OST and Teams, which Teams alone wouldn't do. Read-only findings: ~/.local/share/ost-remaining/teams26334-chatlist-findings.txt (laptop).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Sending a message in a declined meeting's chat sets its lastMeetingUnhideTime as Teams does (only when not set yet), and the chat is listed again in OST and in Teams
- [ ] #2 Unmuting a declined meeting's chat and joining its meeting do the same
- [ ] #3 Tests for each path, and a check against Teams desktop for a test-account meeting
<!-- AC:END -->
