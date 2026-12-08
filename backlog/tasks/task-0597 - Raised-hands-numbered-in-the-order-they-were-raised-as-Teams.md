---
id: TASK-0597
title: Raised hands numbered in the order they were raised, as Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-08T21:18:00Z'
updated_date: '2026-12-08T21:37:00Z'
labels:
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a meeting where several people raise their hands, Teams numbers them 1, 2, 3 in the order they raised. OST numbers them in roster order (CallWindow.qml `hands` = roster.filter(hand)), so the badge-parity agent (TASK-0596) saw different numbers from Teams in two of three runs.

Built so far: the hand state comes from each participant's "raiseHands" published state (src/calling/roster.rs, `hand`: its state id only); PeoplePane sorts and numbers by CallWindow.hands, MeetingTile reads its index (TASK-0049, TASK-0592/0596 for the badge). Nothing keeps when a hand went up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' ordering rule is checked in a test meeting with three or more raised hands
- [x] #2 OST's People pane and video tile hand numbers follow that rule
- [x] #3 A unit test covers the ordering
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find how Teams orders raised hands (its calling bundle; a test meeting).
2. Keep each raised hand's rank in the roster; order and number CallWindow.hands, the People pane and tile badges by it.
3. Unit tests (Rust roster parse, node ordering); live meeting with three hands.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams' rule (Teams web calling bundle, 2026-12-08): a raised hand is a "raiseHands" published state; its typeRank is the participant's raiseHandsRank; the calling UI orders raised hands with orderBy(raiseHandRank, "asc") and numbers the first raiseHandsOrderedRankLimit (20) 1..n (enableRaiseHandsOrderedRank on). typeRank grows with each publish, so a hand lowered and raised again goes to the end.
- Cause in OST: CallWindow.hands was roster.filter(hand) in roster order (the rosterUpdate participants map, keyed by MRI), unrelated to when hands went up.
- Fix: roster Participant.hand_rank (typeRank); raised_hands.mjs handOrder/handNumber used by CallWindow.hands, PeoplePane and MeetingTile; numbers only for the first 20.
- Test meeting (Meet now by OST Test 3 in Teams web on linuxlt, no audio; OST Test Room and OST Test 2 in OST on linuxlt with --join-noaudio --join-raise --join-raise-hold --hands-log, OST_CAMERA_DEVICE=/dev/video99): raised Room, Test 3, Test 2 -> Teams web 1 Room, 2 Test 3, 3 Test 2, and both OSTs logged the same (ranks 826839 < 838564 < 865123). Test 3 lowered and raised again (rank 884260) -> Teams 1 Room, 2 Test 2, 3 Test 3; both OSTs the same. Roster MRI order would have put Test 3 first.
- Tests: desktop/tests/raised_hands.test.mjs, roster::tests::a_raised_hand_keeps_its_rank.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Raised hands are numbered as Teams numbers them: by each hand's raiseHands rank (the service's typeRank, given in the order hands go up), lowest first, the first 20 numbered.

Cause: OST numbered hands in roster order (the roster map's MRI order), so numbers differed from Teams' whenever people raised in a different order.

Changes: roster keeps hand_rank; raised_hands.mjs orders and numbers; CallWindow.hands, People pane and tile badges use it; --hands-log / --join-raise-hold harness flags.

Live (test meeting, Teams web as OST Test 3 + OST as Test Room and Test 2): same numbers as Teams after raising in order and after a lower/raise again.
<!-- SECTION:FINAL_SUMMARY:END -->
