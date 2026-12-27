---
id: TASK-1149
title: 'Calls: an answered call follows the meeting''s mute'
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-25T12:34:00Z'
updated_date: '2026-12-27T00:03:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the meeting mutes you (an organizer's Mute, or Mute all) in a call you answered (someone invited you into the call or meeting), OST does not notice it: the window keeps showing your microphone on while nobody hears you, and unmuting does not ask the meeting first. A call OST placed or joined follows it from the roster, as Teams does. Found while writing TASK-1143.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a call you answered, the meeting muting you shows you muted and stops your microphone, as in a call you joined
- [x] #2 Unmuting after the meeting muted you asks the meeting first, and the microphone opens only once it lets you, as in a call you joined
- [ ] #3 Net tests for both, and a live check with Teams on the other side muting you
- [x] #4 While the meeting has turned attendees' microphones off (no unmute link), the mute button is disabled with Teams' words ("Unable to unmute yourself."), as Teams disables its button
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A deliberate difference from Teams: when the meeting lifts its mute without our asking, Teams reopens the microphone by itself (its mute state 1); OST keeps it shut and tells the others it is muted, so they see what the microphone does.

- 2026-12-25: not a duplicate of TASK-1143 (our own mute told to the others): this is the meeting muting us in an answered call. Code: 399fef8f5 and 035e49341 on branch calls-1149-on-mb067, after TASK-1143's; the answered call's unmute ask is keyed by its callback tag and call id, as a placed call's. PR after #996 and TASK-1125's.

Built so far (#1034): an answered call takes the meeting's mute from its own endpoint in the roster, as a placed call does (an organizer's Mute, Mute all, and Mute all already in force at the answer), also while it is held (told on Resume). Unmuting then asks the meeting first, and only while the conversation gives its unmute link.
- #1: backend::join_audio_tests::answered_meeting_mute_is_read_from_our_endpoint, answered_meeting_mute_reaches_the_answered_call and answered_meeting_mute_reads_only_the_answered_calls_updates; backend::call_waiting::tests::a_held_answered_call_follows_the_meetings_mute and a_held_call_tells_its_own_mute_once_when_shown_again. Drills g1, g2, g6-g8 red at their own tests, as are h1 (run 51943703559) and the held call's told mute (run 51948254658).
- #2: calling::incoming::net_tests::answered_meeting_mute_asks_only_for_a_click and answered_meeting_mute_link_follows_the_conversations_updates; backend::join_audio_tests::answered_meeting_mute_makes_an_unmute_click_ask and answered_meeting_mute_click_turns; backend::meeting_mute_turn_tests::an_answered_calls_unmute_opens_only_its_own_mic. Drills g4, g5 and ka1-ka7 red at their own tests.
Evidence: #1034's runs at ed53b21de, on the branch merged with main 422bc6446: tests 51948254417, clippy 51948254346; the drill set of 2026-12-26 (47 drills in 12 groups, each red at its own test, listed in #1034's description).
Open:
- #3: the net tests for both are there (above), but the live check with Teams on the other side muting us hasn't run yet.
- #4: the Mic button is disabled while the meeting has muted us and gives no unmute link (backend::join_audio_tests::cannot_unmute_self_follows_the_call_shown and the other cannot_unmute_self tests, calling::incoming::net_tests::answered_cannot_unmute_self_only_when_the_meeting_muted_us; drills d1-d5 and bd1-bd4). Its words are Teams' Mic button reason, 'Unable to unmute yourself.', but the criterion quotes 'Cannot unmute' (Teams' People pane). Not ticked until the criterion's quote is settled.

State check 2026-12-27 (main d2a30e618): #4 quoted the wrong words: "Cannot unmute" is what Teams' People pane says beside a person, and the Mic button says "Unable to unmute yourself." (the coordinator, 2026-12-27). OST's Mic button says exactly that today (CallWindow.qml micReasonText, with Teams' own text id), and its People pane says "Cannot unmute". So #4 is met on main by the tests named above: cannot_unmute_self_follows_the_call_shown (the button's state and its words) and answered_cannot_unmute_self_only_when_the_meeting_muted_us.
Open: #3's live check, Teams desktop muting OST in a call OST answered (a test PC with Teams).
<!-- SECTION:NOTES:END -->
