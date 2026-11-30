---
id: TASK-0408
title: 'Join on this device as Teams: Add this device / Transfer to this device'
status: To Do
assignee: []
created_date: '2026-11-30T06:55:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the account is already in a meeting on another device, Teams' "Meeting join" window opens on "How would you like to join on this device?" with two choices (seen on winpc 2026-11-29 from the other-device banner's Join call, TASK-0399):
- Add this device: "Join without audio on this device and keep your other devices in the meeting."
- Transfer to this device: "Join with audio on this device and leave the meeting on your other devices automatically."
OST has neither screen; its pre-join joins as a new endpoint with audio.

Built so far: none of this screen. TASK-0399 shows the banner and opens the ordinary pre-join from Join call.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Joining a meeting this account is already in on another device opens Teams' "How would you like to join on this device?" screen in the pre-join window, as Teams desktop does it, checked side by side
- [ ] #2 Add this device joins without audio and leaves the other device in the meeting, as Teams does
- [ ] #3 Transfer to this device joins with audio and the other device leaves the meeting, as Teams does
<!-- AC:END -->
