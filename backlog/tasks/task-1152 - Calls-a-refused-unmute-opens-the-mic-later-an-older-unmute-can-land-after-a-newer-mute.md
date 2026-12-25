---
id: TASK-1152
title: >-
  Calls: a refused unmute opens the mic later; an older unmute can land after a
  newer mute
status: In Progress
assignee:
  - '@calls'
created_date: '2026-12-25T13:23:00Z'
updated_date: '2026-12-25T19:40:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a meeting you joined that muted you: an unmute the meeting refused (no unmute link, or the request failed) stays pending, so the microphone opens by itself whenever the meeting later lifts its mute; with no unmute link OST even tells the others you are unmuted while your microphone stays shut. And when the meeting lets an unmute through just as you press Mute, the older unmute can land after your mute: the window says muted while the microphone is open. Found while writing TASK-1149.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An unmute the meeting refused or could not be asked for leaves nothing pending: a later lift of the meeting's mute leaves the microphone shut
- [ ] #2 With no unmute link nothing is sent: the others never see you unmuted while the meeting mutes you
- [ ] #3 A mute pressed after the meeting let an unmute through always wins: the microphone is shut and the window shows muted
- [ ] #4 Tests for each, with the test server for the requests
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Open points (not in this fix): conversation updates are taken in the order they come; Teams skips one older than the last (its sequenceNumber), so an update that arrives late could take the unmute link away until the next one. Only the unmute link follows the conversation's updates here; its other links (mute, updateEndpointState, admit and the rest) are still set only when joining and on admission from the lobby.

A deliberate difference from Teams: after a failed ask to unmute, Teams keeps the unmute pending (its mute state 3); OST drops it, so the microphone never opens by itself later.

- 2026-12-25: shipped in v0.6.7 (ee446bb13); reaches main with #996 (0.6.7 into main). The source checks bounded to their own functions are aedae6422 on branch calls-1149-on-mb067. Criteria ticked once #996 is merged, with the tests that prove each.
<!-- SECTION:NOTES:END -->
