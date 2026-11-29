---
id: TASK-0393
title: >-
  Store quick start: meetings an app can't use (channel vs chat meetings) as
  Teams
status: To Do
assignee: []
created_date: '2026-11-29T22:35:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0391. Teams' picker (571721 useGetMeetingOptions, Teams web 2026-11-29) lists every channel meeting and private meeting, then marks a channel meeting unsupported (extensibility "app_not_supported_channel_meetings") when the app has no Team-scope meeting capability, and a private meeting ("app_only_supported_channel_meetings") when it has no GroupChat-scope one; unsupported rows show only while searching, under "Can't add to the following meetings". OST has one `places.meeting` flag and leaves channel meetings out entirely when the app has no channel place, so for such apps a search shows no "Can't add" meetings where Teams does.

Built so far: the meetings list itself (calendar store week, cancelled, all-day, meeting search) matches Teams (TASK-0391); channel reasons (archived, permissions, private/shared) already apply to channel meetings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For an app with meeting support in only one scope, the quick start's meetings while searching show the same rows and the same Can't add section and wording as Teams
<!-- AC:END -->
