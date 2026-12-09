---
id: TASK-0624
title: >-
  Raise hand as Teams: announcements, skin tone, raised-hand popup, auto-lower,
  10 s rollback, Ctrl+Shift+L
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-09T12:12:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (spec §7 L712-729, §13 L962): announcements "Your hand is raised." / "Your hand is lowered."; the published raiseHands state and the hand emoji carry your skin tone; a "Someone raised a hand" popup for 10 s ("{name} + # other(s)"), not while the roster is open or someone is in the lobby; auto-lower after 3000 ms of speaking: "We noticed you've spoken." / "Lowering your hand in a few seconds" [Keep it raised]; optimistic update rolled back after 10 s without confirmation; Ctrl+Shift+L announces raised hands.
Gap items: docs/parity/gaps-calls-meetings.md §10 (Label/announcements, Skin tone, popup, Auto-lower, Optimistic rollback, Ctrl+Shift+L: 6 items).
Built so far: Raise button label/tooltip (desktop/qml/CallWindow.qml:6198), rank order (TASK-0597), lower others/all (src/calling/outgoing.rs:1004, 2791), failure rollback with "Couldn't raise your hand. Try again." (desktop/src/backend_calling.rs:6936), Ctrl+Shift+K; skinTone is always 0 (src/calling/outgoing.rs:557).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Raising and lowering announce Teams' strings
- [x] #2 Your hand state and emoji use your skin tone as Teams does
- [x] #3 Teams' raised-hand popup shows for 10 s under Teams' conditions
- [x] #4 Speaking 3 s with your hand up starts Teams' auto-lower prompt with Keep it raised
- [x] #5 An unconfirmed raise rolls back after 10 s; Ctrl+Shift+L announces raised hands
- [x] #6 Checked side by side with Teams desktop in the test meeting
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' raise-hand flow (898544 UFD v2 alert, 527114 auto-lower, announcements, Ctrl+Shift+L).
2. Optimistic raise with a 10 s rollback in backend_calling.rs; skin tone in the published state.
3. The raised-hand alert and the auto-lower prompt in CallWindow.
4. Live with Teams guests and Teams desktop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built in PR #341.
- Announcements "Your hand is raised." / "Your hand is lowered."; Ctrl+Shift+L announces who has a hand up (calling:kbsf4zsbb_mf).
- Skin tone: content.skinTone in the published raise; the hand glyph uses your tone and others' roster tone (checked live: hand_tone 3 round trip).
- Popup: live Teams has enableUfdV2, whose RaiseHand footer alert replaces the 10 s popup: the newest raiser's name and " + n", not for attendees. OST shows that (checked live: "Stage Guest 6 + 1") and ends it with the call.
- Auto-lower: 3 s of speaking with the hand up opens "Lowering your hand in a few seconds" / "We noticed you've spoken." with Keep it raised; it closes after 8 s and lowers the hand (checked live).
- Rollback: an unconfirmed raise or lower is undone after 10 s (hand_after_roster unit tests; not forced live).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Raise hand now works as Teams: Teams' announcements, your skin tone on the hand, Teams' raised-hand alert (name + n), the auto-lower prompt after 3 s of speaking with Keep it raised, an optimistic raise that rolls back after 10 s without confirmation, and Ctrl+Shift+L.
<!-- SECTION:FINAL_SUMMARY:END -->
