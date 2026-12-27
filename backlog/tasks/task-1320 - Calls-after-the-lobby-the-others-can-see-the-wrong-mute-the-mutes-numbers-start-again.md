---
id: TASK-1320
title: >-
  Calls: after the lobby the others can see the wrong mute, the mute's numbers
  start again
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T16:21:00Z'
labels:
  - calling
  - audio
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A guest who turned the microphone on or off while waiting in a meeting's lobby can look muted to the others while the microphone is open, or look unmuted while it is shut, once let in.

OST tells the meeting its mute with a number that rises with each change (`endpointStateSequenceNumber`). On admission OST takes the meeting's own link and starts that number again at 0 (`admit_from_lobby` in src/calling/outgoing.rs), for the same participant and endpoint. The first states told after admission then repeat numbers the lobby already used, and a meeting that keeps only the newest number ignores them. Teams' own calling code keeps one number for the whole call and never restarts it.

Seen once (slot cb1227l, 2026-12-27, two OSTs): the guest unmuted in the lobby, was let in and muted; about 100 s later the organiser's OST still listed the guest as not muted. That the repeated number is the cause is read from the code, not proven yet.

Who is affected: a call whose mute was told before admission, by a change in the lobby or by a join the pre-join window had prepared (it uses number 1). A guest who joins muted and touches nothing is not: the join carries 0, the admission 1, the next change 2.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The numbers of our mute states go on across admission: the first state told once let in has a higher number than any told in the lobby or with the join, on the meeting's link, also when the admission brings no such link
- [ ] #2 The mute that holds at admission, on or off, is told once right after it
- [ ] #3 Live, both ways, read by Teams on another PC and by OST: muted in the lobby after a change there, let in, unmuted; and unmuted in the lobby, let in, muted
- [ ] #4 Tests with the test service for both ways, and a drill that puts the restart back is red
- [ ] #5 The other places where a count starts again with a new link are checked, one line for each in the notes
<!-- AC:END -->
