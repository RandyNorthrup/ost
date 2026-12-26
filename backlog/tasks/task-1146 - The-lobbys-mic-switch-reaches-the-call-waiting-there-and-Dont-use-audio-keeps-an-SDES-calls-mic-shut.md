---
id: TASK-1146
title: >-
  The lobby's mic switch reaches the call waiting there, and "Don't use audio"
  keeps an SDES call's mic shut
status: Done
assignee:
  - '@claude-callbar'
created_date: '2026-12-25T12:20:00Z'
updated_date: '2026-12-25T19:38:00Z'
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
- [x] #1 The lobby's switch sets the mute of the call waiting in that pre-join's own meeting's lobby at once, through a mute click's own checks (recording consent, the meeting's say, "Don't use audio"); off→on, on→off (muted before admission) and on→off→on end as the switch says
- [x] #2 Another pre-join's switch, or setJoinMuted, never changes a call waiting in another meeting's lobby; once let in, nothing of the lobby's switch is applied a second time
- [x] #3 An SDES call keeps your mute, a hold and "Don't use audio" apart: none lifts another in any order (no audio → headset unmute; no audio → hold → resume; muted → no audio → audio on again), and is_no_audio reads it
- [x] #4 Unit tests and red drills by name for each; both fixes on main and picked onto the 0.6.7 line
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Codex P2 on #981 (lobby switch while recording consent is required): nobody is heard, the switch only shows on while the call stays muted; consent reaches the call only by call events and whether Teams sends them in the lobby is not measured. Not in 0.6.7: its own task on main (the lobby's switch while recording consent is required).
- Codex P1 on #981 (a call that takes over opened the mic after Don't use audio on an SDES call): fixed with mic_shut (your mute, Don't use audio, a hold of ours outside our own merge or consult) in 0.6.7 (cff8812ef) and on #981 (752477d3e). The consult call row: its own task on main (a consult call while the held call has Don't use audio).

AC #1-#3: d14ed5511 (the lobby's switch) and 3ba5b9bc9 (SDES: SdesMic keeps your mute, a hold and Don't use audio apart; is_no_audio reads it), on main through #981 (merge 8c5aa9606, 17:23 UTC). Tests: the_lobby_mic_switch_is_the_lobby_calls_at_once_and_only_its (#1: off→on, on→off, on→off→on; #2: another pre-join's switch is NotThisCall, nothing once let in), the_lobby_mic_switch_goes_the_way_a_click_does_and_only_once (#1: the switch takes mute_to, a click's own path with its consent, meeting and no-audio checks; #2: setJoinMuted never calls mute_to, the admission doesn't toggle a second time), the_admission_tells_the_mute_the_lobby_switch_left (#2), only_the_newest_mute_click_stands (on, off, on can't land as off), an_sdes_calls_no_audio_keeps_the_mic_shut_whatever_comes_after (#3, incoming_net_tests: no audio → headset unmute; no audio → hold → resume; muted → no audio → audio on). AC #4, red drills on #981's head then (c246bb8b3, base run 51792069029: 5540 ran, 0 failed), each red at its own tests: dA (run 51792612923: the switch's meeting not compared; set_muted(muted) in place of sdes_mic.shut()) red in the_lobby_mic_switch_is_the_lobby_calls_at_once_and_only_its and an_sdes_calls_no_audio_keeps_the_mic_shut_whatever_comes_after; dB (51792657386: Main.qml's switch only stores muteOnJoin; is_no_audio reads WebRTC alone) red in the_lobby_mic_switch_goes_the_way_a_click_does_and_only_once and the SDES test; dC (51792703074: the lobby screen doesn't take the call's join; the admission tells only a mute) red in the_admission_tells_the_mute_the_lobby_switch_left and the click test; dD (51792749584: mute_to's turn check removed; only the join's key compared) red in the_lobby_mic_switch_goes_the_way_a_click_does_and_only_once and the_lobby_mic_switch_is_the_lobby_calls_at_once_and_only_its. The later #981 commits (the takeover's mic_shut, its test) touched none of the drilled lines. On the 0.6.7 line: 8c6449d38 and d25605e2e (with 5eeea7dc0's changelog bullet) are in v0.6.7 (91da03a0d, tagged 17:21 UTC).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The lobby's mic switch sets the mute of the call waiting in its own meeting's lobby at once, through a mute click's own checks, and only that call's; once let in, nothing of it is applied a second time. An SDES call keeps your mute, a hold and "Don't use audio" apart, so none lifts another and is_no_audio reads it. Both fixes are on main (#981) and in v0.6.7. Two follow-ups have their own tasks: the lobby's switch while recording consent is required, and a consult call while the held call has Don't use audio.
<!-- SECTION:FINAL_SUMMARY:END -->
