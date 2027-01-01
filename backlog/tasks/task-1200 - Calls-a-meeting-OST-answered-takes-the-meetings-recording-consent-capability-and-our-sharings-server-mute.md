---
id: TASK-1200
title: >-
  Calls: a meeting OST answered takes the meeting's recording consent,
  capability and our sharing's server mute
status: In Progress
assignee:
  - '@calls'
created_date: '2026-12-26T07:42:00Z'
updated_date: '2026-12-28T08:27:00Z'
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

Three more on #1139 (2026-12-27), each with its test:
- The main meeting back from a breakout room, or in its lobby once the room ended, takes the consent changes that came while it was in no slot (adopt_early_consent_back, under the slot's lock as it is stored); its mic and camera are shut there if our agreement is needed. Test a_main_meeting_back_in_the_slot_has_taken_its_kept_consent.
- A Yes or No goes only to the call the question was put in, told apart by its queue and generation, also when that call ended meanwhile and another took its place (Codex). Tests a_consent_answer_goes_to_the_call_it_was_given_in_only and a_consent_answer_is_for_the_call_the_question_was_put_in.
- An unmute opens only the mic of the call it was clicked in; a mute applies to whatever call is there. Test an_unmute_opens_only_the_call_it_was_clicked_in.
Drills for the last two, d1 to d6 and m1, red as predicted (p1200i). Not tested from start to end: leaving a breakout room while the main meeting starts to ask, which needs a live call.

A fourth finding and what CI found on #1139 (2026-12-28):
- A recording that asks stops the call's own camera and sharing with the change itself (apply_recording_consent), under the slot's lock, for placed and answered calls (Codex; b25d71b39). A camera or share the window hears of only after that is shown off, and the call is told. Tests a_recording_that_asks_stops_a_placed_calls_camera_and_share and the same for an answered call, run with real media.
- An answered call holds its consent and got larger by it: the command line's listener ran out of its test thread's 2 MB of stack (only_the_cli_prints_what_it_is_sent). It keeps the answer on the heap now (8ec1e9dba): 602 KiB instead of 2252 KiB in a coverage build, main 1412 KiB.
- Two texts of the answer that Teams doesn't have are in untranslated.txt (c66b1a229).
Runs: p1139d (check, clippy 3 ways, desktop 1624 and the engine's call tests 1712 passed, 0 failed; ten faults in h1 to h3 and g1 to g3 red as predicted), p1139f, p1139g and p1139h (the stack), p1139i (the portal test the coverage build needs dbus-daemon and python3-dbus for, green three times).
Built so far (#1139): AC #1 is built, with its tests and drills; its live check with a real recording is open, and so is the live way back from a breakout room while the main meeting's recording asks. Open too: AC #2 (capability) and #3 (sharing's server mute) on answered calls.

On main after #1216 (2026-12-28), #1139 rebased onto 4aa37dfd9 (head f2b3212e0; the commits named above are 0bafe3ade, 3d5a50c3b and 4d174395c now):
- #1216 leaves out a conversation update older than one the call has had. An older one that asks for our agreement went with it when the newer one was about something else, and nobody was asked. The consent has an order of its own now (Standing::said): an older update counts as long as no newer one, nor the join's answer, said anything of consent; one without a number can ask but never un-ask; nothing else of a late update is taken (tagged_call_logic::late_consent). A deliberate difference from Teams, which leaves the update out whole.
- Tests: the_newest_update_that_says_it_decides_whether_were_asked, an_update_older_than_the_joins_answer_changes_nothing_it_said, an_update_older_than_the_attach_changes_nothing_it_said_of_consent, a_late_update_that_asks_for_consent_still_asks, another_calls_late_consent_isnt_the_shown_calls, a_held_calls_late_update_that_asks_for_consent_still_asks.
Runs at 9e5f723c4: p1139j (check; engine 5170 passed, 0 failed; clippy red for two long types in the new tests), p1139k (nine faults in five builds, red as predicted). At f2b3212e0, which only names those two types: p1139l (clippy 3 ways without a warning, desktop 1693 passed, 0 failed).

Codex's security review of f2b3212e0, both findings fixed in 6634c6b6e (2026-12-28):
- What came for a call still being answered or joined was kept in a list of eight for 30 seconds: updates about other people pushed out the one that asks, and nobody was asked. Now each call has its own record (recording_consent::Kept) of what counts of it in the end, five short updates at most, without an age limit (a call can ring for 60 s), and a call that is stored takes only its own. Tests a_call_has_the_same_from_what_was_kept_as_from_every_update, other_peoples_answers_never_push_out_that_were_asked, what_is_kept_of_a_calls_consent_stays_short, a_kept_consent_change_isnt_pushed_out_nor_taken_by_another_call.
- An answered call without a callback tag took every call's tagged changes. A tagged change is never its own (its callbacks have no tag) and is kept for the call it names. Test another_calls_consent_change_is_kept_for_it_not_taken_here, turned round for that case.
Run p1139n at 6634c6b6e: clippy 3 ways without a warning, desktop 1694 and the engine's call tests 1741 passed, 0 failed; seven faults in six builds, red as predicted.

Codex's third finding on 6634c6b6e, fixed in 3d543c700 (2026-12-28): an invitation that names no call id had no callback tag, so a recording that began to ask while it was being answered was nobody's and the call was stored without asking. Its tag now comes from the link it is attached or accepted by, the same one for the probe, the answer and the call (incoming::invitation_tag): every answered call has a tag. Tests a_call_without_an_id_has_one_tag_from_its_probe_to_its_answer, what_asks_while_a_call_without_an_id_is_answered_is_kept_for_it; another_calls_consent_change_is_kept_for_it_not_taken_here now has such a call in place of one without a tag. None of 33 captured invitations came without a call id.
Run p1139q at 3d543c700, before the rebase onto e9c73340d: clippy 3 ways without a warning, desktop 1695 and the engine's call tests 1742 passed, 0 failed; three faults in four builds, red as predicted.
<!-- SECTION:NOTES:END -->
