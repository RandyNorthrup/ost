---
id: TASK-0852
title: >-
  Message hover bar: shown over the bubble, not anywhere in its row, and moving
  at once to the next message, as Teams
status: To Do
assignee: []
created_date: '2026-12-17T01:39:00Z'
labels:
  - chat
  - ux
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy, from his own use of 0.6.0: the message hover bar (reactions, reply, more) pops up when the pointer is anywhere in the message's row rather than over the chat bubble, and when the pointer moves to another bubble the bar takes a long time to catch up.

Built so far: the hover bar and its menus (TASK-0043, HoverBar.qml, MessageHost.qml), its place on the bubble's edge (TASK-0475, TASK-0785) and its visibility rules with a 1500 ms safe zone (TASK-0645). The delegate-wide HoverHandler (msgHover in Conversation.qml) is what makes the whole row count, and the safe zone holds every other message's bar down for 1.5 s whenever the pointer leaves a message through its top edge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams desktop 26304 measured on a test PC (CDP, test accounts only): the hover region (bubble, header, avatar, the bar itself), any show or hide delay, and moving directly between adjacent messages, for your own and others' messages and for grouped consecutive messages
- [ ] #2 The bar shows when the pointer is over the region Teams uses and not in the rest of the row; moving onto the bar keeps it
- [ ] #3 Moving the pointer from one message to another switches the bar in the next frame: pointer-move-to-frame latency measured before and after with a sub-ms clock
- [ ] #4 The safe zone holds a bar only as Teams does and never holds back the bar of the message the pointer is over
- [ ] #5 A QML test: hovering the bubble shows the bar, hovering the empty row area does not, and moving between bubbles switches it within one frame
<!-- AC:END -->
