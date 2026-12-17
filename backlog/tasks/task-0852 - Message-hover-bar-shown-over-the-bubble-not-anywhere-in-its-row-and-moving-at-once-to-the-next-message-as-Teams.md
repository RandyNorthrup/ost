---
id: TASK-0852
title: >-
  Message hover bar: shown over the bubble, not anywhere in its row, and moving
  at once to the next message, as Teams
status: In Progress
assignee: []
created_date: '2026-12-17T01:39:00Z'
updated_date: '2026-12-17T02:13:00Z'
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
- [x] #1 Teams desktop 26304 measured on a test PC (CDP, test accounts only): the hover region (bubble, header, avatar, the bar itself), any show or hide delay, and moving directly between adjacent messages, for your own and others' messages and for grouped consecutive messages
- [ ] #2 The bar shows when the pointer is over the region Teams uses and not in the rest of the row; moving onto the bar keeps it
- [ ] #3 Moving the pointer from one message to another switches the bar in the next frame: pointer-move-to-frame latency measured before and after with a sub-ms clock
- [ ] #4 The safe zone holds a bar only as Teams does and never holds back the bar of the message the pointer is over
- [ ] #5 A QML test: hovering the bubble shows the bar, hovering the empty row area does not, and moving between bubbles switches it within one frame
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams desktop measured (testpc1, 2026-12-17 02:05-02:12 UTC; Teams 26334.1703.5459.7547, WebView2 159, as ost-test1 in the 1:1 with OST Test 3, CDP pointer moves; three messages of my own posted and deleted again):
- Region: the bubble only. No bar over the name and time line, the row's empty space on either side, or 1-3 px outside the bubble: others' messages, your own, single and grouped (2 px apart) alike.
- Show: the next frame, 2-5 ms after the move (idle PC; 15-23 ms in the bubble's top 2 px). Hide, leaving away from the bar: the next frame. No delays.
- Between adjacent bubbles: the next bubble's bar in the first frame after the pointer reaches it. Moving up, the lower message's bar covers the bubble (or name line) above; on it, that bar stays.
- Safe zone: leaving a grouped bubble at its far top corner, diagonally across empty space to the bar, kept the bar up all the way; straight up instead (away from the bar), it hid on the next frame: Fluent's triangle, not a timer.
- The bar's root (message-actions-container, a fui-PopoverSurface) is opaque white with no backdrop; the ··· menu's MenuPopover white with shadow16.
<!-- SECTION:NOTES:END -->
