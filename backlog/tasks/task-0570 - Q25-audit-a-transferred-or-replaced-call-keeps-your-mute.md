---
id: TASK-0570
title: 'Q25 audit: a transferred or replaced call keeps your mute'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-05T23:52:00Z'
updated_date: '2026-12-06T00:53:00Z'
labels:
  - security
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 audit's round-2 preview: when someone transferred a call you were muted in, OST placed the new call with the microphone on while its window still showed Muted. A replacement call (consult transfer) was answered with the microphone on even if you had muted the call it replaced.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A call placed for a transfer starts with the mute state of the call it replaces, in the call and in the window
- [x] #2 A replacement call is answered with the microphone as the replaced call had it
- [x] #3 A test covers how the carried mute state is decided
- [x] #4 A test shows that a call taking over a muted call sends silence at the media layer and tells the conversation it's muted
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found by the Q25 round-2 preview security pass (main 42cf9547 + #262/#263/#264), verified by hand:
- take_transfer placed the transfer target call with place_transfer_call (a fresh session, unmuted) and never set the call or call_muted: a muted user streamed live audio to the transfer target while the window showed Muted.
- A replacement invitation was answered by answer_rung with microphone_on = true and call_muted false, whatever the replaced call was.
Present since v0.2.0.

Fix: carried_mute(active, outgoing) picks the replaced call mute (answered call first). take_transfer reads it before placing, sets it on the new call first thing and in the window; the replacement branch stores it in CallSlot.replacement_muted, which answer_rung takes and answers with (microphone_on = !muted, call_muted = muted).

Test: backend_helper_tests::a_call_taking_over_keeps_the_mute. Not live-checked: a transfer needs two signed-in Teams accounts with calling, and linuxlt was under the benchmark lock.

- Media-layer test (coordinator request): the take-over is OutgoingCall::take_over_mute (engine): set_muted at once, then the endpoint state (muted) is published, as Teams shows others your mute. Test outgoing::net_tests::a_call_taking_over_a_muted_call_sends_silence_and_says_so: two real WebRTC sessions on loopback (webrtc_audio session_tests helpers, now visible to calling tests); after take_over_mute(true) a 440 Hz tone at A plays below RMS 500 at B and one updateEndpointState (muted, seq 1) goes out; take_over_mute(false) keeps the tone audible and sends nothing. Passed on testpc2 (cargo test -p teams-cli --features audio).
- Teams parity: NOT checked live in Teams desktop (a transfer needs three accounts with calling and a transfer from one Teams client; not run). The fix keeps the mute the window already showed; whether Teams desktop keeps or resets mute on a blind transfer is unverified. If Teams resets it, OST should then also show unmuted; the privacy bug (mic on while showing Muted) is fixed either way.

- Codex review: (1) replacement_muted is now keyed to the replacement invitation (call_waiting::waiting_key) and taken on every answer, so a replacement that ends unanswered can never mute a later call; (2) the transfer reads the mute when the new call connects (set at once) and again at the hand-over under the call-slot lock, so an unmute made while the target rang counts. call_slot_scopes and call_waiting tests pass on testpc2.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A transferred or replaced call keeps your mute.

- Transfers: the new call starts with the old call mute, set on the call at once and shown in the window (before: microphone on while the window showed Muted).
- Replacements (consult transfer): answered with the microphone as the replaced call had it.

Test: backend_helper_tests::a_call_taking_over_keeps_the_mute. Not live-checked.
<!-- SECTION:FINAL_SUMMARY:END -->
