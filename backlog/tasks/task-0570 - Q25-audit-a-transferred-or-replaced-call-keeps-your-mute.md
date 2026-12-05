---
id: TASK-0570
title: 'Q25 audit: a transferred or replaced call keeps your mute'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-05T23:52:00Z'
updated_date: '2026-12-05T23:53:00Z'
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
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found by the Q25 round-2 preview security pass (main 42cf9547 + #262/#263/#264), verified by hand:
- take_transfer placed the transfer target call with place_transfer_call (a fresh session, unmuted) and never set the call or call_muted: a muted user streamed live audio to the transfer target while the window showed Muted.
- A replacement invitation was answered by answer_rung with microphone_on = true and call_muted false, whatever the replaced call was.
Present since v0.2.0.

Fix: carried_mute(active, outgoing) picks the replaced call mute (answered call first). take_transfer reads it before placing, sets it on the new call first thing and in the window; the replacement branch stores it in CallSlot.replacement_muted, which answer_rung takes and answers with (microphone_on = !muted, call_muted = muted).

Test: backend_helper_tests::a_call_taking_over_keeps_the_mute. Not live-checked: a transfer needs two signed-in Teams accounts with calling, and linuxlt was under the benchmark lock.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A transferred or replaced call keeps your mute.

- Transfers: the new call starts with the old call mute, set on the call at once and shown in the window (before: microphone on while the window showed Muted).
- Replacements (consult transfer): answered with the microphone as the replaced call had it.

Test: backend_helper_tests::a_call_taking_over_keeps_the_mute. Not live-checked.
<!-- SECTION:FINAL_SUMMARY:END -->
