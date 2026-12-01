---
id: TASK-0423
title: >-
  Channel window and post window: post cards at Teams' width in a wide window,
  as Teams
status: Done
assignee:
  - '@claude-task-0423'
created_date: '2026-12-01T17:08:00Z'
updated_date: '2026-12-01T21:33:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0421 (2026-12-01). Teams desktop's channel pop-out ("Open in new window" on a channel) and its post pop-out ("Open conversation in new window"), maximized on winpc (1280 x 680 CSS px), draw the post card 910 wide, centred (x 184 to 1094), with the reply's name and time on one line. OST's ChannelWindow (ChannelPosts compact) and ThreadWindow (PostThread in a window) keep the card 30 in from each edge at any width, so at 1280 the card is about 1218 wide, and the post window puts a reply's time under its name. The file cards themselves match (TASK-0421). Built so far: the narrow (588 wide) pop-out layout, measured for TASK-0081/0082.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The channel window's post cards have Teams' width and position at the pop-out's sizes (narrow and maximized), checked side by side
- [x] #2 The post window's card and its replies' headers match Teams' post pop-out at the same sizes, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams' channel pop-out and post pop-out on winpc (CDP, read-only) at 588, 719, 720, 900, 1100 and maximized 1280: card width/position, runway and footer rules, header rows, compose box.
2. ChannelPosts: a `windowed` mode; ChannelWindow compact only under 720, wide card min(910, W-178) centred in W-2, Post in channel and compose 88 into a footer of at most 1056.
3. PostThread: the window uses the wide layout from 720 (card min(910, W-178) centred, 20 down, reply name and time on one line), reply box 76/78 into the footer.
4. Harness --popout-width-test logs both windows' geometry at the same sizes; compare with Teams side by side.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams measured on winpc 2026-12-01 (ost-test1, OST Test Team > OST test channel 2, CDP read-only, windows resized with Browser.setWindowBounds):
- Both pop-outs switch at 720 wide (719: narrow, 720: wide). Narrow: runway 14 + padding 16 (card 30 in, W-62 wide), names over times; post window card 7 down.
- Wide: runway padding 74 and max-width 1058, card max-width 91rem = 910, centred in the window less 2 px (1280: x 184-1094; 1100: x 94; 720: x 88, 542 wide). Names and times on one line (post name 21.8 down, time 10 after, 25.1 down; reply name 1.4 down, time 8 after), the main window's layout. Post window card 20 down.
- Channel window footer: max-width 1056 centred, Post in channel and the post compose 88 in (1280: button 199, compose 199 + 880).
- Post window footer: max-width 1056, reply box 76 in, 78 at the right (1280: box 187 + 904; 720: 76 + 566; narrow 28 / 30).

OST side by side (testpc2 WSLg, OST Test 3, `--popout-width-test`, same post OST TEST 421 in OST test channel 2, at 588x493, 719, 720, 1100x600 and 1280x680):
- Channel window card x/width: 30/526, 30/657, 88/542, 94/910, 184/910 (Teams 30/526, 30/657.3, 88/542, 94/910, 184/910). Post in channel: 30, 30, 88, 109, 199 (Teams the same). Compose box at 1280: 199 + 880 drawn (Teams 199 + 880). From 720 the names and times are on one line.
- Post window card x/y/width: 30/7/526, 30/7/657, 88/20/542, 94/20/910, 184/20/910 (Teams the same). Reply box x/width/right: 28/530/30, 28/661/30, 76/566/78, 97/904/99, 187/904/189 (Teams the same). Post name 21.8 and time 25.1 down, reply name and time on one line from 720 (Teams 21.8/25.1, one line).
- Left over, not layout: the post window's file cards show without Teams' preview area in this run, and Teams' post-window header has a Copilot button OST lacks; both outside this task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Teams' channel pop-out and post pop-out switch to a wide layout at 720 px: the card is at most 910 (91rem) and centred, names and times sit on one line, and the footer (Post in channel, the post compose, the reply box) is at most 1056 wide. OST kept both windows in their narrow layout at any width. Now they match Teams at every size.

Changes:
- ChannelPosts: a `windowed` mode. The card is min(910, W-178) wide, centred in W-2, and Post in channel sits 88 into the footer. ChannelWindow is compact only under 720, and its compose box sits 88 into the footer.
- PostThread: a window uses the wide layout from 720 (card min(910, W-178), centred, 20 down, reply name and time on one line), with the reply box 76/78 into the footer. The pane is unchanged.
- Harness `--popout-width-test` logs both windows' geometry at 588, 719, 720, 1100 and 1280.

Tests: measured Teams on winpc with CDP (read-only) and ran OST's harness on testpc2 at the same sizes; every card, button and compose position matches (see notes).
<!-- SECTION:FINAL_SUMMARY:END -->
