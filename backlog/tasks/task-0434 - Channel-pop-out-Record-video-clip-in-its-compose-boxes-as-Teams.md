---
id: TASK-0434
title: 'Channel pop-out: Record video clip in its compose boxes as Teams'
status: To Do
assignee: []
created_date: '2026-12-01T23:35:00Z'
labels:
  - channels
  - video-clips
dependencies:
  - TASK-0425
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0424 (2026-12-01): Teams' channel pop-out offers Record video clip in the new post box and the reply boxes (+ menu), as its main window does. OST's channel window (ChannelWindow) hosts the posts list without a clip recorder, so its boxes hide Record video clip. Waits on TASK-0425 (PR #142), which makes the recorder record only the chosen microphone.

Built so far: the recorder (VideoClipRecorder, MessageHost.recordClipFor) for the main window's compose boxes and the post view (canRecordClip / recordClipRequested in ComposeBox, ChannelPosts and PostThread); ChannelPosts asks its host (root.host.canRecordClip, recordClipFor), which ChannelWindow's host doesn't provide.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The channel window's new post box and reply boxes offer Record video clip as Teams' pop-out does
- [ ] #2 A clip recorded there lands in the box it was asked from and posts as from the main window
- [ ] #3 The recorder there uses only the chosen (virtual in tests) microphone, as TASK-0425 makes it
<!-- AC:END -->
