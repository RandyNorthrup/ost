---
id: TASK-1200
title: >-
  Calls: a meeting OST answered takes the meeting's recording consent,
  capability and our sharing's server mute
status: To Do
assignee:
  - '@calls'
created_date: '2026-12-26T07:42:00Z'
updated_date: '2026-12-27T06:56:00Z'
labels:
  - calls
  - bug
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a call or meeting OST answered (a group call, a meeting that calls us), the meeting's recording consent, its capability (lock, what attendees may do) and our sharing's server mute never reach the call. On the call shown, on_call_event passes recordingConsentDetails, meetingCapability and onsentToRecording only to the placed call (slot.outgoing), and reads our sharing's server mute only on the placed call's endpoint. ActiveCall has no recording-consent or capability state. A held answered call misses them the same way (held_event, Resume's ui.recording_consent and ui.capability read from the placed call).

The worst part: under an explicit-recording-consent policy, once recording starts the meeting asks for consent, but OST never shows the prompt and never holds the mic, camera or share, so we can speak and send unconsented. Teams holds them until the person agrees. Found while fixing a held answered call's meeting mute (TASK-1149, Codex on the stack's PR, 2026-12-26).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An answered meeting call takes the meeting's recording consent, shown and enforced: the prompt shows, and the mic, camera and share stay off until the person agrees, as for a joined meeting; a test and a drill
- [ ] #2 An answered meeting call takes the meeting's capability (lock, attendee limits), shown and held, as a joined meeting does; a test and a drill
- [ ] #3 An answered meeting call reads our sharing's server mute (Share's rules), shown and held, as a joined meeting does; a test and a drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1139, main): the 0.6.9 fix ported onto main (aa9513c17) with commit 5 (every camera and share start reads the call's consent; start mutes gated). Runs at 534d43ff7: p1200d (check, clippy 3 ways, engine 4738, desktop 1206, audio-only 339 passed, 0 failed; all 174 QML test files; each commit compiles alone) and p1200f (clippy, desktop 1206/0; drills e1 to e6 red as predicted). p1200e's 13 drills of the answered-call gate go into the PR before the merge. Open: AC #2 (capability) and #3 (sharing's server mute) on answered calls.

Codex on #1139 (2026-12-27), both held and fixed in one commit: (1) a joined call's consent changes kept while it joined were replayed only after the join showed, so an older "not asked" could undo a newer "asked"; every start that stores a placed or joined call now takes them under the slot's lock first (adopt_early_consent_placed), test a_joined_calls_kept_consent_is_taken_as_it_is_stored. (2) a camera click that waited for the slot asked whichever call was shown by then, and Yes turned that call's camera on; the click checks its own call first (camera_click) and the camera's and mic's questions go only to the call still shown, test a_camera_click_asks_only_the_call_it_was_for.
<!-- SECTION:NOTES:END -->
