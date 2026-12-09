---
id: TASK-0623
title: >-
  People pane rows and participant menu as Teams: secondary lines, state text,
  trailing icons, full ··· menu, People badge
status: To Do
assignee: []
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-09T02:48:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (spec §6 L643-693, §7 L724): row secondary line "Organizer" / "Moderator" / "Meeting guest" / "External" / room name; state text "Calling..." with inline [Cancel], "On hold", "Declined" [Retry], "Muting...", "Action failed". Trailing icons in order: video off, signer, Pinned, Spotlighted, PSTN, audio off, raised hand with rank and skin-tone hand, Cannot share video, mic Cannot unmute/Muted/Unmuted. Participant ··· on hover and right-click: Mute participant, Allow/Disable mic and camera, Lower hand, Pin for me, Spotlight, Fit/Fill, Edit display name (self), Make a presenter/attendee, Remove. Services: renameParticipant, per-participant attendee restrictions. People badge = lobby count + raised hands (non-attendees), aria "{n} people with new activity. Show participants".
Gap items: docs/parity/gaps-calls-meetings.md §8 (Row secondary line, Trailing icons, Participant menu, Services, Ringing participants), §9 (People badge): 6 items.
Built so far: PeoplePane.qml rows with Organizer line (:671), Calling... (:712), hand rank, pin and mic icons; ··· menu with Mute, Pin, Spotlight, roles, Remove, Report (:747); services mute/mute all/remove/role/restrictions/lock (src/calling/outgoing.rs:780, 804, 839, 3314); badge lobby-else-hands (CallWindow.qml:6188).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rows show Teams' secondary lines and state texts, including Cancel for someone being rung and Retry for a decline
- [ ] #2 Rows show Teams' trailing icons in Teams' order
- [ ] #3 The participant menu opens on hover ··· and right-click with Teams' items for your role, and each works against Teams desktop
- [ ] #4 Edit display name and per-person mic/camera restrictions call Teams' services
- [ ] #5 The People badge and its aria match Teams with people in the lobby and hands raised
- [ ] #6 Checked side by side with Teams desktop in the test meeting
- [ ] #7 Chat members not in the call get Ring, and the People added to the chat section gets Ring all, as Teams
<!-- AC:END -->
