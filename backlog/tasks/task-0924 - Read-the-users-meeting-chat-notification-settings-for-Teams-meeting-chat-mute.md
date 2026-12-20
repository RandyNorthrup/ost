---
id: TASK-0924
title: >-
  Read the user's meeting-chat notification settings for Teams' meeting-chat
  mute
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-20T18:20:00Z'
updated_date: '2026-12-20T22:51:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies:
  - TASK-0911
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 mutes a meeting chat whose alerts property says nothing by its meeting-chat notification settings (module 141703's tD): in its v1 RSVP mode meetingChatNotification, meetingChatNotificationForAcceptedMeetings and meetingChatNotificationForTentativeMeetings; in v2 meetingChatNotificationRSVPv2Accepted, Tentative, Follow, NoResponse and Declined. It reads them from the user's preferences (the chat settings, T.Ed(userPreferencesManager)). TASK-0911 applies the defaults only (a meeting chat you didn't make is muted unless you answered Accepted, Tentative or Follow), so a user who changed the setting in Teams sees OST mute differently.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST reads the meeting-chat notification settings from the user's Teams preferences, as Teams does, and the meeting-chat mute uses them, with a unit test for each setting value
- [ ] #2 Checked live: a setting changed in Teams for a test account changes which meeting chats OST mutes, as it changes Teams'
<!-- AC:END -->
