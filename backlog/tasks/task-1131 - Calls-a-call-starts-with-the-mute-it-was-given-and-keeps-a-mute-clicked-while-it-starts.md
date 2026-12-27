---
id: TASK-1131
title: >-
  Calls: a call starts with the mute it was given, and keeps a mute clicked
  while it starts
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-25T04:05:00Z'
updated_date: '2026-12-26T14:05:00Z'
labels:
  - calls
  - privacy
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call you answered muted, joined with the microphone off, or were moved into by a transfer could send your voice for its first moments, and the call window's mute button could show a mute the call didn't have (after a hold, or after a click while the call was still starting). A mute you clicked while an answered call was connecting, or while a transfer's new call was being placed, could be set back to unmuted once the call was up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A call that is answered, joined, placed by a transfer or moved to this device starts with the mute it was given, from its first packet
- [x] #2 The call window shows the call's own mute and audio: never an unmute the call doesn't have, and a call brought back from hold shows the mute it has now
- [x] #3 A mute clicked while an answered call connects is still on once the call is up
- [x] #4 A transfer's new call keeps a mute clicked while it is placed, also when the old call has ended meanwhile; an old call that was unmuted never unmutes it
- [x] #5 A call that takes over (a replacement, a transfer's new call) starts with the microphone as shut as in the call it replaces: your mute, "Don't use audio" or a hold of ours
- [x] #6 Live: an answered call muted while it connects stays muted once it is up, in OST and on the caller's Teams
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Code: 3d7e217a0 (main, v0.6.6: the mute handed in with every start, one writer for the window's mute and audio mirrors); c7a224e88 (an answer keeps a mute clicked while it connects), c14fba466 (a transfer keeps a mute clicked while its new call is placed) and cff8812ef (a call that takes over starts with the old call's mic as shut there), all in v0.6.7 and on main through 0.6.7's merge-back (#996). On main, 8c5aa9606 left the transfer's two source checks out of a_call_taking_over_starts_with_the_old_calls_mic_shut until that code arrived with #996.

Proof, each test passed in #996's Build and test (run 51835516864, job 160256275856):
- #1: backend::join_audio_tests::a_started_call_is_stored_with_the_mute_its_start_had, backend::join_audio_tests::a_mute_during_a_move_reaches_the_call_being_left, calling::webrtc_audio::session_tests::a_call_muted_as_it_starts_sends_nothing_from_its_first_packet, calling::webrtc_audio::session_tests::a_call_unmuted_as_it_starts_is_heard_from_its_first_packet, calling::webrtc_audio::session_tests::the_media_prepared_for_a_call_takes_the_mute_handed_in, calling::outgoing::net_tests::a_preheated_join_keeps_a_mute_made_while_it_was_on_its_way.
- #2: backend::join_audio_tests::a_call_shown_takes_the_windows_mute_never_an_unmute, backend::join_audio_tests::an_older_window_update_leaves_the_mirror_as_a_click_set_it, backend::call_waiting::tests::a_call_brought_back_shows_the_mute_it_has_now.
- #3: calling::incoming::net_tests::an_answer_keeps_a_mute_clicked_while_it_connects, calling::incoming::tests::an_answer_leaves_a_handed_in_mute_as_it_is.
- #4: backend::superseded_call_tests::a_transfer_muted_on_the_way_stays_muted_when_the_old_call_is_gone.
- #5: backend::calling_logic::tests::a_call_taking_over_starts_with_the_old_calls_mic_shut, calling::incoming::net_tests::a_webrtc_calls_no_audio_hands_a_shut_mic_to_the_call_after_it.

#6 waits: live1143 (2026-12-25 19:50 UTC, linuxlt and testpc1, Teams desktop 26334) showed an answered call's mute clicks reaching the caller's tile, but its "while connecting" click landed while the call still rang, so it proved nothing for #6. live1143c (2026-12-25 23:38 UTC) clicks from the call's own change to "connecting" and is read for #6. A mute while the call rings isn't offered anywhere (the toast has Accept and Decline only, the call window opens from "calling"/"connecting", Ctrl+Shift+M and a headset's mute act only on a connected call).

State check 2026-12-26 (main e61ddf69b): #1-#5 are ticked here. #6's tick (the live run of 2026-12-26) is on calls-backlog-1226d: its caller's-tile half needs the answered call to tell its mute (PR #1034's code). It comes to main with #1034, and the task is Done then.

#6 ticked. live1143e, 2026-12-26 10:40-10:48 UTC: OST on linuxlt as OST Test 3 (harness build of #1034's head 14ad26e85, which holds c7a224e88, ef735b094 and 9be56a0ec; the rebased head fb1d22578 changes only a test fixture), called by Teams desktop 26334.1708.5530.6563 on testpc1 as OST Test 1. Each try clicks Mute in the turn after the call's own change to "connecting"; a moment counts when OST's shown mute and the caller's roster tile agree, 8-10 s after each step. Three tries: C1 after OST started, C2 after a call that ended muted, C3 after one that ended unmuted. Evidence: ~/.cache/ost-agents/calls/t1143/live/out/r-20261226T104005Z (observed1143e.txt, the tile screenshots) and slote/steps.log. Each try logged "after state=connecting clicked=true", then "then state=connected muted=true"; 10 s later OST showed muted=true and the caller's tile showed OST Test 3 muted: 3 of 3 tries valid and agreeing. Seen on the way: C2's "at" line (the first change away from ringing) still read muted=true from the call before; its start value (unmuted) followed in the same turn, before the click, as the runner's note expects.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A call you answered muted, joined with the microphone off, or moved into starts with that mute, and a mute clicked while it starts stays on: in OST and, live, on the caller's Teams (2026-12-26). On main through #996 and #1034.
<!-- SECTION:FINAL_SUMMARY:END -->
