---
id: TASK-1320
title: >-
  Calls: after the lobby the others can see the wrong mute, the mute's numbers
  start again
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T16:21:00Z'
updated_date: '2026-12-27T23:18:00Z'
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
- [x] #1 The numbers of our mute states go on across admission: the first state told once let in has a higher number than any told in the lobby or with the join, on the meeting's link, also when the admission brings no such link
- [x] #2 The mute that holds at admission, on or off, is told once right after it
- [x] #3 Live, both ways, read by Teams on Windows, a client apart from OST's code (Teams on testpc2's Windows, both OSTs in its WSL), and by OST: muted in the lobby after a change there, let in, unmuted; and unmuted in the lobby, let in, muted
- [x] #4 Tests with the test service for both ways, and a drill that puts the restart back is red
- [x] #5 The other places where a count starts again with a new link are checked, one line for each in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**The fix** (branch task-1320-mute-numbers, 9bf6ca328): on admission the link changes and the number goes on. The admission tells the mute as it is, on or off. It leaves out an open microphone while the meeting has us muted, because that request asks the meeting to unmute us.

**Tests** (#1, #2, #4; cloud run t1320a on a1172b87a, the same code, 2026-12-27): 6285 passed, both clippy runs clean. With the test service, both ways: the numbers and the link of each telling, an admission without such a link, a lobby without one. Four drills, each red where predicted: the restart put back; an open microphone not told on admission; an open one told while the meeting has us muted; the lobby's link dropped when the admission brings none.

**Live** (#2, #3; slot m1320b, 2026-12-27 20:28-20:41 UTC, test PC, two OSTs and Teams on Windows in one meeting, test accounts; old build 3e65df624, fixed build a1172b87a). The guest changed the microphone in the lobby, was let in, then pressed it three times. The organiser's OST and Teams were read 18 to 26 s after each press.

| Build | Changed in the lobby | Let in | 1st press | 2nd | 3rd |
|---|---|---|---|---|---|
| old | on, then off | right | wrong: on, both others saw muted | right | right |
| fixed | on, then off | right | right | right | right |
| fixed | on | right | right | right | right |
| old | on | right | wrong: off, both others saw not muted | right | right |

- Both wrong readings were still wrong at the second look, 37 to 42 s after the press. The PC was no busier than for the right ones: CPU 20 % and 19 % (highest 22 and 25), about 6 GB free, WSL load 0.23 and 0.65 on 12 cores. All sixteen readings had 18 to 28 %.
- The cause is confirmed by counting. The guest's log has one "Endpoint state" line for each telling. First old round: 1 to 3 in the lobby (the first right after the join), then 1 again on admission, the lost press was 2, the next 3 (muted, as the others saw it anyway), and 4 got through. Second old round: 1 and 2 in the lobby, nothing on admission, the lost press was 1, the next 2 (again what the others saw), and 3 got through. The meeting answered each one with HTTP 200, dropped or not.
- The fixed build told the mute once right after each admission.
- So a guest who joins and touches nothing in the lobby was not affected: 1 with the join, 1 on admission, 2 with the first change.

**The other counts that could start again with a new link** (#5, read in src/calling on main):
- Published states (hand, reactions, recording consent and others; `state_seq`): one count for the call, never set back.
- Event layout (`layout_seq`): raised to the highest number seen, never lowered.
- Live state of an event: takes the meeting's own number.
- Media descriptions of a placed call (camera, screen): when the leg moves, the link changes and the count stays; it starts at 0 only when there was none.
- Media descriptions of an answered call: set once, a later link is refused.
- Endpoint state of an answered call (`Teller`): made once with the call, its count is kept.
- Content sharing: each session has its own ID and starts at 1.

**#3's wording changed** (the coordinator's decision, 2026-12-27): it said "read by Teams on another PC". Teams ran on the test PC's Windows and both OSTs in that PC's WSL, each signed in to its own account. What the criterion is for is a reader that isn't OST's own code, and Teams was that.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
On admission from the lobby the call takes the meeting's own link and its mute's number now goes on instead of starting again, so the first changes made after being let in aren't dropped (#1194). The mute that holds at that moment, on or off, is told once right after admission; an open microphone is left out while the meeting has the guest muted.

Shown by tests with the test service for both ways, four drills that turn them red, and a live meeting with Teams on Windows and two OSTs: the old build was wrong once in each direction, the fixed build right in all readings. The other counts in the calling code were checked; none starts again with a new link.
<!-- SECTION:FINAL_SUMMARY:END -->
