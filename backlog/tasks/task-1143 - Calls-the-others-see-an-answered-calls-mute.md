---
id: TASK-1143
title: 'Calls: the others see an answered call''s mute'
status: To Do
assignee:
  - '@calls'
created_date: '2026-12-25T12:06:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a call OST answered (someone called you, or invited you into a call), muting and unmuting never reaches the others: they see the microphone state the answer sent (on, unless you answered muted) for the whole call, whatever you do. A call OST placed or joined tells it (updateEndpointState), as Teams does. Nobody hears you while you're muted; only their mute icon is wrong.

Steps: find, from Teams' code and from OST's own answered calls, where the answer's acknowledgement says the endpoint state goes; then OST tells it on every mute and unmute of an answered call, and when the mute was clicked before the answer went out; then a live check with Teams on the other side.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Where an answered call's mute is told is named with evidence (Teams' code and an answered call's acknowledgement)
- [ ] #2 An answered call tells its mute and unmute as a placed call does, and a mute clicked while the call connected is told once it is up; net tests show each request
- [ ] #3 Live with Teams on the other side: mute, unmute, and a mute clicked before the answer went out each show on the other side's tile as in a Teams-to-Teams call
<!-- AC:END -->
