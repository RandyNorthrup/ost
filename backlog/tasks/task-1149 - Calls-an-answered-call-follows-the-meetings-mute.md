---
id: TASK-1149
title: 'Calls: an answered call follows the meeting''s mute'
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-25T12:34:00Z'
updated_date: '2026-12-25T22:32:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the meeting mutes you (an organizer's Mute, or Mute all) in a call you answered (someone invited you into the call or meeting), OST does not notice it: the window keeps showing your microphone on while nobody hears you, and unmuting does not ask the meeting first. A call OST placed or joined follows it from the roster, as Teams does. Found while writing TASK-1143.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a call you answered, the meeting muting you shows you muted and stops your microphone, as in a call you joined
- [ ] #2 Unmuting after the meeting muted you asks the meeting first, and the microphone opens only once it lets you, as in a call you joined
- [ ] #3 Net tests for both, and a live check with Teams on the other side muting you
- [ ] #4 While the meeting has turned attendees' microphones off (no unmute link), the mute button is disabled with Teams' words ("Cannot unmute"), as Teams disables its button
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A deliberate difference from Teams: when the meeting lifts its mute without our asking, Teams reopens the microphone by itself (its mute state 1); OST keeps it shut and tells the others it is muted, so they see what the microphone does.

- 2026-12-25: not a duplicate of TASK-1143 (our own mute told to the others): this is the meeting muting us in an answered call. Code: 399fef8f5 and 035e49341 on branch calls-1149-on-mb067, after TASK-1143's; the answered call's unmute ask is keyed by its callback tag and call id, as a placed call's. PR after #996 and TASK-1125's.
<!-- SECTION:NOTES:END -->
