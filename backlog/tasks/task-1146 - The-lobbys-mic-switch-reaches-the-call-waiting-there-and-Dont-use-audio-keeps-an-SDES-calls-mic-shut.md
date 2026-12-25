---
id: TASK-1146
title: >-
  The lobby's mic switch reaches the call waiting there, and "Don't use audio"
  keeps an SDES call's mic shut
status: To Do
assignee: []
created_date: '2026-12-25T12:20:00Z'
updated_date: '2026-12-25T15:47:00Z'
labels:
  - calling
  - audio
dependencies: []
priority: high
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two findings by Codex on #979 (the v0.6.6 merge-back), both new in 0.6.6; they follow TASK-1131 and TASK-1126 (not dependencies here: their task files aren't on this branch).

1. Since TASK-1131 a meeting join starts with the pre-join's mic from its first frame (JOIN_MUTED, read once at the join). Changing the mic in the lobby only stored it for the admission, which no longer looked at it: joined with the mic off and switched on in the lobby, the call was let in muted (the call window then showed muted). 0.6.5 started unmuted and applied the switch once admitted. The other way (on, then off in the lobby) ended muted at admission, as in 0.6.5, unmuted from admission until then.

2. Since TASK-1126 "Don't use audio" on an SDES call (an offer without DTLS, or OST_SDES_ANSWER in dev-hooks builds) only set the media's one mute flag: is_no_audio read the WebRTC media alone, so the call said it had audio again and the headset guard failed, and a headset's unmute or a resume opened the mic. Teams 26334 always offers DTLS too (docs/qa/remote-control/1to1-teams-26334-26304-live.txt run 5), so no live call is known to reach it; offers without a fingerprint weren't measured (PSTN/SBC).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The lobby's switch sets the mute of the call waiting in that pre-join's own meeting's lobby at once, through a mute click's own checks (recording consent, the meeting's say, "Don't use audio"); off→on, on→off (muted before admission) and on→off→on end as the switch says
- [ ] #2 Another pre-join's switch, or setJoinMuted, never changes a call waiting in another meeting's lobby; once let in, nothing of the lobby's switch is applied a second time
- [ ] #3 An SDES call keeps your mute, a hold and "Don't use audio" apart: none lifts another in any order (no audio → headset unmute; no audio → hold → resume; muted → no audio → audio on again), and is_no_audio reads it
- [ ] #4 Unit tests and red drills by name for each; both fixes on main and picked onto the 0.6.7 line
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Codex P2 on #981 (lobby switch while recording consent is required): nobody is heard, the switch only shows on while the call stays muted; consent reaches the call only by call events and whether Teams sends them in the lobby is not measured. Not in 0.6.7: its own task on main (the lobby's switch while recording consent is required).
- Codex P1 on #981 (a call that takes over opened the mic after Don't use audio on an SDES call): fixed with mic_shut (your mute, Don't use audio, a hold of ours outside our own merge or consult) in 0.6.7 (cff8812ef) and on #981 (752477d3e). The consult call row: its own task on main (a consult call while the held call has Don't use audio).
<!-- SECTION:NOTES:END -->
