---
id: TASK-0423
title: >-
  Channel window and post window: post cards at Teams' width in a wide window,
  as Teams
status: To Do
assignee: []
created_date: '2026-12-01T17:08:00Z'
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
- [ ] #1 The channel window's post cards have Teams' width and position at the pop-out's sizes (narrow and maximized), checked side by side
- [ ] #2 The post window's card and its replies' headers match Teams' post pop-out at the same sizes, checked side by side
<!-- AC:END -->
