---
id: TASK-0475
title: >-
  Hover bar stays inside the message list: short incoming messages, posts and
  replies, as Teams
status: In Progress
assignee:
  - '@claude-hoverbar'
created_date: '2026-12-03T07:59:00Z'
updated_date: '2026-12-03T08:27:00Z'
labels:
  - desktop
  - messaging
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy: hovering a short incoming message bubble opened the reactions/actions hover bar to the left, under the sidebar, clipped. Conversation.qml right-aligned the bar with the bubble (x = bubble.x + bubble.width - width), so a bubble narrower than the bar pushed it past the list's left edge. Same right-anchored pattern in channel posts/replies (ChannelPosts, PostThread, Discover) at narrow widths. Conversation is shared by chats, thread panes, chat pop-outs and the meeting chat.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a short incoming message the hover bar stays fully inside the message list (aligned to the bubble's left edge when right-aligning would overflow), matching Teams desktop
- [ ] #2 Own messages and long messages keep Teams' alignment; the bar never extends past either side of the list, also in a narrow window
- [ ] #3 Channel posts, replies, thread panes, chat pop-outs, meeting chat and Discover use the same clamp helper
- [ ] #4 Reaction picker and ··· menu opened from the bar stay inside the window
- [ ] #5 A test covers the clamp math; live before/after screenshot on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams desktop: short/long incoming and own messages, full and half-screen window
2. One helper (qml/hover_bar.js barX) for every HoverBar x: Conversation (chats, threads, pop-outs, meeting chat), ChannelPosts, PostThread, DiscoverView
3. Node test of the math (desktop/tests/hover_bar.test.mjs)
4. Live before/after on linuxlt (test3, short incoming "ok")
<!-- SECTION:PLAN:END -->
