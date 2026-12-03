---
id: TASK-0475
title: >-
  Hover bar stays inside the message list: short incoming messages, posts and
  replies, as Teams
status: Done
assignee:
  - '@claude-hoverbar'
created_date: '2026-12-03T07:59:00Z'
updated_date: '2026-12-03T08:56:00Z'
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
- [x] #1 On a short incoming message the hover bar stays fully inside the message list (aligned to the bubble's left edge when right-aligning would overflow), matching Teams desktop
- [x] #2 Own messages and long messages keep Teams' alignment; the bar never extends past either side of the list, also in a narrow window
- [x] #3 Channel posts, replies, thread panes, chat pop-outs, meeting chat and Discover use the same clamp helper
- [x] #4 Reaction picker and ··· menu opened from the bar stay inside the window
- [x] #5 A test covers the clamp math; live before/after screenshot on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams desktop: short/long incoming and own messages, full and half-screen window
2. One helper (qml/hover_bar.js barX) for every HoverBar x: Conversation (chats, threads, pop-outs, meeting chat), ChannelPosts, PostThread, DiscoverView
3. Node test of the math (desktop/tests/hover_bar.test.mjs)
4. Live before/after on linuxlt (test3, short incoming "ok")
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams reference: testpc1 and testpc2 were both in another agent's TASK-0469 meeting test (OST and an RC probe on screen), so measured on winpc's Teams desktop (Windows 10, ost-test1), ost-test1's 1:1 with OST Test 3. Sent "ok" both ways (test accounts) for short messages.
- Teams: the bar's end lines up with the message's end for your messages and other people's, long and short. A short incoming "ok": the bar is shifted so it starts exactly at the chat pane's left border (pixel-measured: bar 582..950, pane border at 581; bubble starts at 690), i.e. Fluent's popover shift with no padding, not lined up with the bubble. Same in a half-screen (960 px) window.
- Fix: desktop/qml/hover_bar.js barX(anchorX, anchorWidth, barWidth, areaWidth) = clamp(end-aligned x, 0, area - bar). Used by Conversation (chats; thread panes, chat pop-outs, meeting chat and search/tab panes all use Conversation), ChannelPosts post + reply bars, PostThread post + reply bars, DiscoverView post + reply bars.
- Reaction picker and ··· menu are Popups with margins 8, so Qt already keeps them inside the window; now they open from a bar that is inside the list. Checked live.
- desktop/tests/hover_bar.test.mjs (node --test, run by CI's desktop/tests/*.test.mjs step): 7 cases, pass.
- Live on linuxlt (ghbuild harness binary, OST_PROFILE=test3, chat with OST Test 1, real pointer hover via uinput): before (old build) the bar on the short incoming "ok" was cut at the list's left edge; after it starts at the edge, all reactions visible. Own short "ok" and long incoming messages keep the end alignment; a 720 px window shows the same shift; More reactions and ··· open fully inside the window.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hover bar stays inside the message list, as Teams places it.

Cause: Conversation.qml placed the reactions/actions bar at `bubble.x + bubble.width - width`. For an incoming message narrower than the bar, that put the bar's start left of the message list, under the chat list, clipped (Randy's report). Channel posts, replies, the post thread and Discover used the same end-anchored formula with no clamp, so a card narrower than the bar (a narrow window) clipped too.

Fix:
- New desktop/qml/hover_bar.js `barX(anchorX, anchorWidth, barWidth, areaWidth)`: end-aligned with the message, then clamped into [0, areaWidth - barWidth] (the start wins when the list is narrower than the bar). Matches Teams desktop, measured: a short incoming message's bar starts exactly at the chat pane's edge (Fluent popover shift, no padding), full width and in a half-screen window; own and long messages stay end-aligned.
- Used by every HoverBar: Conversation (so chats, thread panes, chat pop-outs, meeting chat), ChannelPosts and PostThread post and reply bars, DiscoverView post and reply bars. Listed in desktop/build.rs.
- The reaction picker and ··· menu were already Popups kept inside the window (margins 8); checked live from the shifted bar.

Tests:
- desktop/tests/hover_bar.test.mjs (node --test): end alignment, short own/incoming, both-sides invariant over a grid, narrow list, posts/replies.
- Live on linuxlt (test3, chat with OST Test 1, real pointer hover): before/after screenshots of the short incoming "ok"; own short, long incoming, 720 px window, More reactions and ··· menu.

Not verified: the Teams reference was winpc (Windows 10) because both Windows 11 test PCs were in another agent's meeting test; Teams desktop is the same web client on both.
<!-- SECTION:FINAL_SUMMARY:END -->
