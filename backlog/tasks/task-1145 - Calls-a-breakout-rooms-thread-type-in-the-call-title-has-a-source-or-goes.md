---
id: TASK-1145
title: 'Calls: a breakout room''s thread type in the call title has a source or goes'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-25T12:10:00Z'
updated_date: '2026-12-27T03:40:00Z'
labels:
  - calls
  - cleanup
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The call title's conversation kind treats a threadType of "breakoutroom" or "breakout" as a breakout room. Nothing captured and nothing in Teams' code shows that value: a breakout room's chat is a meeting thread (19:meeting_..., threadType meeting), and Teams knows a room by the meeting's scenario or its breakout room details, not by the thread type.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Either a capture (Teams Rooms or a breakout room) shows the server giving that thread type, named in the code, or the arm and its use in the call title are removed
- [x] #2 The call title's tests cover the kept or the removed case
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Look for the value in the captures and in Teams' code. 2. Take the arm and its kind out. 3. A test that a room's call is titled as a meeting's.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1: Teams 26334's code carries isBreakoutRoom beside threadType wherever it handles a chat, so the thread type doesn't tell a room apart; the captures quoted in this repo (tests and docs) have no such value either. The arm in conversation_kind and ConversationKind::BreakoutRoom are gone (src/calling/room_mode.rs). A room's chat has threadType meeting, so its title is what it was: the topic, else "OST meeting".

#2: a_breakout_rooms_call_is_titled_as_a_meeting (src/calling/room_mode.rs). Run in a container on 2026-12-27: the library's 4,737 tests passed, clippy clean; with a thread type of its own put back for a breakout room, this test alone of the call title's failed.
<!-- SECTION:NOTES:END -->
