---
id: TASK-1447
title: >-
  Calls: every question in the call window closes when the window turns to
  another call
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-31T21:15:00Z'
updated_date: '2027-01-01T00:17:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The questions and pickers in the call window belong to the call they were opened in, but most of them stay open when the window turns to another call: a held call comes back because the call shown ended, or a waiting call is accepted over it. The answer then goes to the call now shown. TASK-1446 closes the Leave menu and its questions (End the meeting, Leave, Restart the event); the others are still open to it. Found by reading CallWindow.qml, not seen live.

These act for other people, so a late answer is felt in a call nobody meant:
- everyone in the call: Mute everyone, Lower all hands, Lock/Unlock the meeting and its Try again, Disable or Allow mic/camera for attendees, Turn off Interpreter for all, Cancel tracker for all, Spotlight, Turn on RTT for everyone, Start/End the meeting or event for everyone and its Try again, the meeting options
- one or some people: Make a presenter/attendee, Admit a suspected guest, Invite, Transfer, Request control
- breakout rooms: Assign people, Rename, Send an announcement, Delete a room, Remove all rooms, Import from a file and Overwrite

These change only our own side of the call, or what we show in it: Turn audio on, phone audio, Stop presenting, sharing a file or a camera, Merge calls, the menus.

They get the same cure: they close when the window turns to another call, and when the call ends.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A held call coming back into the window, a waiting call accepted over the shown one, and the end of the call each close every question, picker and menu of the call window; nothing is sent for the call now shown
- [x] #2 One test goes over all of them by itself, found from the window and not from a list kept by hand, and is red for one that stays open, so a new question can't be forgotten
- [x] #3 A question that is meant to stay open over a call change is named in that test with its reason
- [x] #4 What was typed or chosen in a closed question doesn't show up when the same question opens in the other call
- [x] #5 A request of the call window for its meeting (mute all, lock, admit, roles, breakout and room devices, event, interpreter, agenda, captions) goes to the call it was pressed in, shown or on hold by the time it is sent, or to nobody: not to a held call that came back, nor to the same meeting joined again
- [x] #6 A request to the meeting's recorder belongs to the call it was pressed in; a Stop takes back a start still waiting; a failure is told only while the window shows the call it was pressed in
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Two commits: the questions close with their call (close_popups.mjs, as a conversation's do; the parts that are no popups too), and the requests are tied to the call pressed (Pressed, from TASK-1446; the recorder's in recorder_press_logic.rs). Tests: one over every popup found in a real CallWindow, one for what acts on closing, and the recorder's wait against the test server.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every question, picker and menu of the call window closes when the window turns to another call or the call ends, with what is open inside it (close_popups.mjs), and closing sends nothing. Your own settings stay open; the test names each with its reason. What the window asks of a meeting notes its call at the press (Pressed, TASK-1446) and goes to that one, shown or on hold by then, or to nobody; the recorder's requests too (recorder_press_logic.rs), where a Stop takes back a start still waiting. A failure is told only while the window shows its call.

Tests: tst_call_window_asks_close.qml over every popup it finds in a real CallWindow, in four ways of changing the call; recorder_press_logic_tests.rs and call_pressed_logic_tests.rs against the test server; six faults put in on purpose, each red in the predicted tests only. Not seen live.
<!-- SECTION:FINAL_SUMMARY:END -->
