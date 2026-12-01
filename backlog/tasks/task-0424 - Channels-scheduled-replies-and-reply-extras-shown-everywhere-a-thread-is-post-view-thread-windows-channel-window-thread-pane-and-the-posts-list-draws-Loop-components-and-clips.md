---
id: TASK-0424
title: >-
  Channels: scheduled replies shown in the post view, thread windows and channel
  window, and the posts list draws Loop components and clips
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-01T17:27:00Z'
updated_date: '2026-12-01T22:13:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Posts list: PostBody draws a reply's (and post's) video clip (flow video, VideoClipCard 400 wide, 2 px around) and Loop component (fluidEmbedCard, LoopCard embed, 8 under the text), as measured in Teams on winpc.
2. Meet Now from a reply: Teams' createCallConfiguration only asks for meetup generation for an ad hoc channel meeting with no messageId; OST asked for it with the post as messageId, so the service keyed a new meeting by its own "Meeting started" reply and never posted "Meeting ended". Send enableGroupCallMeetupGeneration false for a reply's Meet Now.
3. Scheduled replies in windows: backend windowScheduledJson (your scheduled drafts in channels shown by thread windows and channel pop-outs), loaded when a window opens and with every scheduled-list refresh; editScheduled finds a draft there and keeps its thread. PostThread (post view, thread windows) appends them with "Sending on", #FAFAFA, Edit (editScheduled) and Delete; ChannelWindow passes them to its posts list.
4. Harness --reply-extras-test=cards|windows; live checks on linuxlt (OST Test 3, virtual mic) and Teams on winpc; meetnow run to confirm the Meeting ended row.
<!-- SECTION:PLAN:END -->
