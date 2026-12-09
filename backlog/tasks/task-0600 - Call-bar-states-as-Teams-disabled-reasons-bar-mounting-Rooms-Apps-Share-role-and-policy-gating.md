---
id: TASK-0600
title: >-
  Call bar states as Teams: disabled reasons, bar mounting, Rooms/Apps/Share
  role and policy gating
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §1 L41-46, §1.4, §9 L820-827): the bar is mounted only in Connected / Staging / Local- or RemoteHold, (P2P only) Connecting / EarlyMedia, or InLobby with the lobby variant, and is hidden in a moderated meeting's staging phase. A visible control that can't work gets `forceDisabledReason` in precedence OnHold, Disconnected, InLobby (only Leave has isLobbyEnabled), StagingRoom (unless isStagingRoom), GreenRoom (items with isGreenRoomDisabled: React and most View options), ImmersiveView. Rooms needs a scheduled meeting and an organizer or breakout manager (self-select participants see it), hidden in screen-share calls, cancelled meetings and when isBreakoutRoomsAllowed is false. Apps is hidden in 1:1 PSTN calls and town halls. Share is blocked for attendees with "Only meeting organizers and presenters can share"; Camera/Mic/Share follow AV-over-IP policy, VDI and appliance mode.
Gap items: docs/parity/gaps-calls-meetings.md §1 (1 item: bar mounting), §2 (4 items: disabled reasons, Rooms, Apps, Camera/Mic/Share gating); §9 (1 item: moderated staging).
Built so far: visibility rules in src/calling/ubar.rs `Facts::shows` (React, Rooms for organizers in meetings, Apps hidden in PSTN/test calls and for town hall attendees); on-hold disabling from the config's isOnHold (desktop/qml/CallWindow.qml:1464 holdOk, controlEnabled at :1562); attendee mic/camera restriction tooltips (CallWindow.qml:6286, 6306); the lobby wait keeps the pre-join (TASK-0049); town hall staging screen (CallWindow.qml:2903).

Also (spec §2 L434): a moderated meeting's staging phase shows "A moderator is required…" on the pre-join and hides the bar. Built: green room (TASK-0184), lobby chat (TASK-0110), Suspected threats (desktop/qml/PeoplePane.qml:155), not-admitted retry screen (TASK-0106).

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The call bar is hidden while a meeting is connecting, after it ends and in a moderated meeting's staging phase, and shown in exactly the states Teams mounts it in (P2P Connecting/EarlyMedia included)
- [ ] #2 Disabled controls follow Teams' forceDisabledReason precedence (OnHold, Disconnected, InLobby, StagingRoom, GreenRoom), with GreenRoom disabling React and the isGreenRoomDisabled View options
- [ ] #3 Rooms shows for breakout managers and self-select participants and hides in cancelled meetings, screen-share calls and when isBreakoutRoomsAllowed is false; Apps hides in town halls for organizers and presenters
- [ ] #4 An attendee's Share is disabled with "Only meeting organizers and presenters can share", and Camera/Mic/Share honour the AV-over-IP meeting policy
- [ ] #5 A moderated meeting before a moderator joins shows Teams' staging text on the pre-join, with the bar hidden
- [ ] #6 Unit tests in src/calling/ubar.rs cover each rule; a live side-by-side with Teams desktop (organizer, presenter and attendee in a scheduled meeting, plus a held 1:1 call) matches control by control
<!-- AC:END -->
