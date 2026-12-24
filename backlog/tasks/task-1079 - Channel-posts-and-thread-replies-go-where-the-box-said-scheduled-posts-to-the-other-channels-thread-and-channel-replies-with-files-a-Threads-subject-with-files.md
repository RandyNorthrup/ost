---
id: TASK-1079
title: >-
  Channel posts and thread replies go where the box said: scheduled posts to the
  other channels, thread-and-channel replies with files, a Threads subject with
  files
status: To Do
assignee: []
created_date: '2026-12-24T06:39:00Z'
labels:
  - channels
  - compose
  - 0.6.5
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f; code traces, not yet reproduced). F6: a new channel post with Post in other channels, then Schedule message: Schedule stays offered after channels are picked (ComposeBox.qml:3022) and the chips stay shown (:716), but the scheduled body is built on post_body, which writes crossPostChannels = [] for every channel post (src/api/outbox.rs:565, via src/api/scheduled.rs:31-40); cross-posting happens only in the immediate path (outbox.rs:717-743). The post goes to one channel. F5: the thread pane's Send to thread and channel with files: sendThreadFilesHtml has no also-channel argument (ComposeBox.qml:2764), the Loop message after it goes with false (:2769), and send_files_in never sets shared_in_main (backend_chat.rs:12852-12935). The reply never shows in the channel. F7: in a Threads-layout channel, Add a subject is offered with files (ComposeBox.qml:122); composeState passes it (Conversation.qml:7453), the files check looks only at postKept (ComposeSend.qml:110), and the files path doesn't take next_post (backend_chat.rs:1701-1709). The new thread has no subject, which can ride on a later message instead.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 F6: a scheduled post with other channels picked goes to all of them as Teams does it (read in Teams' code), or Send refuses the mix with a word and the box keeps everything
- [ ] #2 F5: a thread-and-channel reply with files shows in the channel as Teams does it, or Send refuses it with a word and the box keeps everything
- [ ] #3 F7: a Threads-layout message with a subject and files starts its thread with the subject, or Send refuses it with a word and the box keeps everything; the subject never rides on another message
- [ ] #4 Tests for each, each with a red drill
<!-- AC:END -->
