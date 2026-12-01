---
id: TASK-0424
title: >-
  Channels: scheduled replies shown in the post view, thread windows and channel
  window, and the posts list draws Loop components and clips
status: To Do
assignee: []
created_date: '2026-12-01T17:27:00Z'
updated_date: '2026-12-01T17:47:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0420 (2026-12-01, Teams desktop 26304 on winpc). Teams shows your scheduled reply at the end of its thread ("Sending on {day} at {time}", #FAFAFA, Edit and Delete) wherever the thread shows, and draws a reply's Loop component and video clip card in the posts list. Built so far (TASK-0420): replies carry Loop, schedule, importance and clips from the posts list's reply box, the post view and a Threads thread pane; the main window's posts list and a Threads thread pane show scheduled replies (with Edit and Delete), and the posts list shows Important replies. Left: scheduled replies in the post view (PostThread), thread windows and the channel pop-out (ChannelWindow, which also has no recorder); the posts list draws a reply's Loop component (FluidEmbedCard) and clip card (it shows their text only); after OST's End meeting (HTTP 204) for a reply's Meet Now, Teams' thread showed "Meeting started" but no "Meeting ended" row (Teams' own End meeting posts one).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The posts list draws a reply's Loop component and video clip card as Teams
- [ ] #2 Ending a reply's Meet Now from OST leaves Teams' Meeting ended row in the thread, as Teams' End meeting does
- [ ] #3 A scheduled reply shows in its thread in the post view, a thread window and the channel window as Teams shows it, with Edit and Delete
<!-- AC:END -->
