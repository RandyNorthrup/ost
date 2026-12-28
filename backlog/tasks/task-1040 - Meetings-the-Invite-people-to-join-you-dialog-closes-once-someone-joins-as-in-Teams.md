---
id: TASK-1040
title: >-
  Meetings: what the "Invite people to join you" dialog does when someone joins,
  as in Teams
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-23T23:27:00Z'
updated_date: '2026-12-27T01:30:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST opens "Invite people to join you" (Copy meeting link / Add participants / Share via default email) on landing in your Meet now while you're alone (Teams' ShareMeetingInviteDialog with isOpeningOnLanding, InviteDialog.qml). It stays open, dimming the stage, after someone else has joined: in the 0.6.4 live check of 2026-12-23 23:00 UTC (testpc1, test4 in OST, test1 joining from Teams on the web) it was still up with People 2, over the call's notices. What Teams does with its landing dialog when another participant joins is not measured yet (it may close it, or leave it until dismissed). Shot: ~/.cache/ost-agents/calls/t064live/out/r-20261223T230010Z/1-shot-recording.png (also 2- and 3-shot-*.png). Found by the calls agent; for the call bar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams desktop does with its landing invite dialog when another participant joins is measured (closes, stays, or changes) and recorded with the build
- [ ] #2 OST does the same when another participant joins; your own second device doesn't count as someone joining
- [ ] #3 Opened again from the call bar while others are in, it behaves as Teams' does
- [ ] #4 Tests with a drill, and one live meeting where a second account joins while the dialog is up
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in the code of Teams 26334.1703.5459.7547 on 2026-12-27 (file and character position; nothing tried live).
- Opens by itself: once per call, for the organizer of a Meet now, when nobody else is connecting, connected, on hold or in the lobby; not when casting and not on a content-only screen. (552128-d7ef93ad84d34617.js, 155186; the setting for it is on in the production configuration.)
- When someone joins: in a normal call window nothing closes it. The dialog's own rule asks for "nobody else in the call" only on a screen that can't be operated (a room's display). (share-meeting-invite-dialog-61ecf46409ef7059.js, 26546 to 29400; config-prod-f36e33779b121485.js, 201286.)
- What closes it: its close button, Escape, a click outside it, and Add participants, which opens the People pane. (Same file, 11205.) OST's InviteDialog.qml closes on Escape, a click outside and Add participants too.
- So by the code OST's dialog staying open when somebody joins is what Teams does. Not covered by reading: a server-side setting that differs for a tenant, and the live look #1 and #4 ask for.
<!-- SECTION:NOTES:END -->
