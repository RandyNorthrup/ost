---
id: TASK-0434
title: 'Channel pop-out: Record video clip in its compose boxes as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T23:35:00Z'
updated_date: '2026-12-02T08:22:00Z'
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
- [x] #1 The channel window's new post box and reply boxes offer Record video clip as Teams' pop-out does
- [x] #2 A clip recorded there lands in the box it was asked from and posts as from the main window
- [x] #3 The recorder there uses only the chosen (virtual in tests) microphone, as TASK-0425 makes it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Factor the recorder and its box bookkeeping out of Conversation into ClipBoxes.qml (recordFor, dropClip, retryClip, render/upload results by box); Conversation uses it with the same behaviour
2. ChannelWindow: a ClipBoxes for the channel; MessageHost canRecordClip + recordClipFor/drop/retry for the reply and edit boxes; the new post box offers Record video clip and posts the clip through a new backend.sendChannelClipPost (clip card before the text, AMS reference), as the main window does with sendWithClip
3. Harness --channel-window-clip-test=<post|reply|close>: camera off (refuses with any camera listed), mic on via OST_MIC_DEVICE or silent
4. Live on testpc WSL with a virtual mic and a pactl source-output watcher that kills OST by pid; delete the test posts after
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: ChannelPosts asks root.host.canRecordClip / recordClipFor, which ChannelWindow's MessageHost didn't set. The window had no recorder, and backend.sendChannelPost couldn't carry a clip.
- ClipBoxes.qml (new): the recorder plus the bookkeeping for each box (recordFor, dropClip, retryClip, and matching render/upload results to their box). Moved out of Conversation, which uses it with the same behaviour. The main compose box's Remove and Retry go through it, and adoptAndSend registers the compose box as waiting.
- ChannelWindow:
  - Its own ClipBoxes, stored for the channel; the recorder opens over the window.
  - The host sets canRecordClip and handles record, drop and retry for the reply and post-edit boxes.
  - The new post box offers Record video clip, waits for the clip to be stored, then sends it with the new backend.sendChannelClipPost (the clip card before the text, the recording in amsreferences, as send_with_clip).
  - Discard drops the clip. Closing the window discards a recording under way, its frames and clips not yet posted (VideoClipRecorder.discard()).
- Harness --channel-window-clip-test=<post|reply|close|delete>: camera off (refuses to record if any camera is listed); mic on via OST_MIC_DEVICE.
- Live check setup (testpc1 WSL, OST Test 3, OST Test Team > OST test channel):
  - Virtual mic ost_t434_mic (null sink plus remap-source), with a 440 Hz tone in its sink.
  - OST_MIC_DEVICE=ost_t434_mic; BROWSER=/bin/true plus no-op xdg-open/wslview shims.
  - No camera exists (/dev/video* absent; the recorder listed none).
- Mic watcher: polled pactl list source-outputs every ~0.3 s and would have killed OST by pid if its stream showed up on any other source.
  - cpal's PipeWire stream carries no application.process.id (media.name cpal-capture-<pid>, node.name ost-desktop). So the first post run's watcher, which matched by process id, saw nothing.
  - That clip's audio was the tone (-15.1 dB), so it did record from ost_t434_mic, and WSL has no real microphones.
  - Every later run matched cpal-capture-<pid>: the stream was only ever on ost_t434_mic, and no alert fired.
- post: + menu shows Record video clip, Change permissions and Post in other channels. A 12 s clip went into the new post box, was stored and posted; the server copy has videos 1; the audio is the tone at -15.1 dB.
- reply: + menu shows Schedule message, Set delivery options, Record video clip and Meet Now. The clip went into that reply box, and the reply went into the post's thread with videos 1; tone at -15.1 dB.
- close: closing the window 6 s into a recording ended OST's mic stream at once and left no recording file.
- Main window: --recorder-test --recorder-mic still works through ClipBoxes, with its stream only on ost_t434_mic.
- Until the server copy loads, a sent clip post shows as text ("Video-Clip..."), as in the main window (the outbox's lie_view).
- Cleanup:
  - The test posts and the reply were deleted (1796190550237, 1796194152221, 1796195248141). The first post stays as a tombstone because it had a reply.
  - Local recordings and frames were removed, the virtual mic modules unloaded and /tmp/t434 deleted.
  - The stored clips stay in the media store, which has no delete.

- Codex round 1:
  - The recorder (a fixed 800x584 dialog) did not fit the pop-out default 588x493 window. ClipBoxes now grows a smaller window to hold it before opening (16 px margin, capped at its screen).
  - The post edit box now forwards clip Remove and Retry to the host, and Cancel drops its clip.
  - Re-checked live on testpc1 (reply mode, default window size): the window grew to 832x616 with the whole recorder inside. The mic stream was only on ost_t434_mic, and the reply came back with videos 1.
  - Cleanup: that reply (1796199386722) was deleted, and the recordings, mic modules and /tmp/t434 were removed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The channel pop-out now offers Record video clip in its new post box and its reply boxes, as Teams' pop-out does. A clip recorded there goes into the box it was asked from and posts as it does from the main window.

Changes:
- ClipBoxes.qml: the recorder and its bookkeeping for each box, shared by Conversation and ChannelWindow.
- ChannelWindow:
  - It has its own recorder, and the host provides canRecordClip, recordClipFor, drop and retry.
  - The new post box sends its clip with backend.sendChannelClipPost.
  - Closing the window discards a recording under way and any clips not yet posted.
- backend.rs: send_channel_clip_post puts the clip card before the text and adds an AMS reference; it shares send_channel_post_as with send_channel_post.
- Harness: --channel-window-clip-test=<post|reply|close|delete>.

Verified on testpc1 WSL with a virtual mic (OST_MIC_DEVICE) and a pactl watcher:
- The recorder opened only that mic, and each clip recorded its tone.
- The camera was off, and no camera exists there.
- The test posts were deleted.
<!-- SECTION:FINAL_SUMMARY:END -->
