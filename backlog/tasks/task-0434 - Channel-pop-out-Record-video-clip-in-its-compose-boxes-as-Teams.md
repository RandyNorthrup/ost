---
id: TASK-0434
title: 'Channel pop-out: Record video clip in its compose boxes as Teams'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-01T23:35:00Z'
updated_date: '2026-12-02T05:19:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Factor the recorder and its box bookkeeping out of Conversation into ClipBoxes.qml (recordFor, dropClip, retryClip, render/upload results by box); Conversation uses it with the same behaviour
2. ChannelWindow: a ClipBoxes for the channel; MessageHost canRecordClip + recordClipFor/drop/retry for the reply and edit boxes; the new post box offers Record video clip and posts the clip through a new backend.sendChannelClipPost (clip card before the text, AMS reference), as the main window does with sendWithClip
3. Harness --channel-window-clip-test=<post|reply|close>: camera off (refuses with any camera listed), mic on via OST_MIC_DEVICE or silent
4. Live on testpc WSL with a virtual mic and a pactl source-output watcher that kills OST by pid; delete the test posts after
<!-- SECTION:PLAN:END -->
