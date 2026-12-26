---
id: TASK-1152
title: >-
  Calls: a refused unmute opens the mic later; an older unmute can land after a
  newer mute
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-25T13:23:00Z'
updated_date: '2026-12-25T22:32:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a meeting you joined that muted you: an unmute the meeting refused (no unmute link, or the request failed) stays pending, so the microphone opens by itself whenever the meeting later lifts its mute; with no unmute link OST even tells the others you are unmuted while your microphone stays shut. And when the meeting lets an unmute through just as you press Mute, the older unmute can land after your mute: the window says muted while the microphone is open. Found while writing TASK-1149.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An unmute the meeting refused or could not be asked for leaves nothing pending: a later lift of the meeting's mute leaves the microphone shut
- [x] #2 With no unmute link nothing is sent: the others never see you unmuted while the meeting mutes you
- [x] #3 A mute pressed after the meeting let an unmute through always wins: the microphone is shut and the window shows muted
- [x] #4 Tests for each, with the test server for the requests
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
0.6.7's fix (release/0.6.7), reaching main with its merge-back: an unmute click pends only when the meeting can be asked (its unmute link, no recording consent required) and a failed ask clears it unless a newer click came; the unmute link follows the conversation's updates; the meeting's unmute opens the mic only if no newer click came since it was decided and the meeting hasn't muted us again, checked under the slot's lock before set_muted(false).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Open points (not in this fix): conversation updates are taken in the order they come; Teams skips one older than the last (its sequenceNumber), so an update that arrives late could take the unmute link away until the next one. Only the unmute link follows the conversation's updates here; its other links (mute, updateEndpointState, admit and the rest) are still set only when joining and on admission from the lobby.

A deliberate difference from Teams: after a failed ask to unmute, Teams keeps the unmute pending (its mute state 3); OST drops it, so the microphone never opens by itself later.

Evidence, on main 9c03fecf9 (#996, 0.6.7's merge-back): all of these passed in #996's CI, run 51835516864, job Build and test 160256275856.
- #1: backend.rs meeting_mute_turn_tests: meeting_unmute_pends_only_when_it_can_be_asked (no link or consent required: nothing pends, and a later lift is MeetingMuteTurn::Nothing), meeting_unmute_failed_ask_leaves_nothing_pending (a failed ask clears unless a newer click came; then a lift leaves the mic shut), meeting_unmute_turns_check_before_they_act (mute_to pends only as unmute_pends says and clears with failed_ask_clears). calling::outgoing::net_tests::meeting_unmute_refused_fails_and_tells_nothing (the test server refuses the ask: an error to the click, no endpoint state).
- #2: calling::outgoing::net_tests::meeting_unmute_without_its_link_sends_nothing (no ask and no endpoint state reach the test server) and meeting_unmute_link_follows_the_conversations_updates (an update that takes the link away leaves a click asking nothing).
- #3: meeting_unmute_stands_only_as_decided (a click newer than the decision, or the meeting muting us again, keeps the mic shut) and meeting_unmute_turns_check_before_they_act (the check comes before call.set_muted(false) in the meeting's unmute turn). A mute click goes through mute_to, which shows muted and counts a new turn, so the older unmute no longer stands.
- #4: the requests are tested against the test server (the three net tests above); the turn order and what pends are rows in meeting_mute_turn_tests.

- 2026-12-25: shipped in v0.6.7 (ee446bb13); reaches main with #996 (0.6.7 into main). The source checks bounded to their own functions are aedae6422 on branch calls-1149-on-mb067. Criteria ticked once #996 is merged, with the tests that prove each.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
On main through 0.6.7's merge-back (#996, 9c03fecf9). A refused or unaskable unmute leaves nothing pending, so a later lift of the meeting's mute leaves the mic shut; with no unmute link nothing is sent; and a mute clicked after the meeting let an unmute through wins, because the meeting's unmute opens the mic only when no newer click came. Net tests against the test server cover the requests, rows cover the turns; all passed in #996's CI (run 51835516864).
<!-- SECTION:FINAL_SUMMARY:END -->
