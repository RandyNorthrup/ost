---
id: TASK-0409
title: >-
  Activity: a channel item opens its post as Teams (channel header with the
  post's subject, the post and its replies)
status: In Progress
assignee:
  - '@t409'
created_date: '2026-11-30T07:13:00Z'
updated_date: '2026-12-01T04:13:00Z'
labels:
  - activity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0401 on 2026-11-29. In Teams desktop 26304 (winpc, ost-test1) a channel reply in Activity (e.g. "OST Test 3 replied to message", OST Test Team > General) opens beside the feed as the channel's post view: header "General" over the post's subject ("Design review") with Go to channel, the post and its replies, a "This message has been deleted." bar for a deleted reply, and "Reply in thread". OST's Activity (Main.qml onOpenItem) calls backend.selectChat(thread_id, name), which shows the channel under the actor's name ("OST Test 3") with its Posts tabs and, at first, "No posts yet". Evidence: audit/shots-D/t-activity.png and TASK-0401's act-again.png.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A channel activity item (reply, mention, reaction) opens beside the feed as Teams' post view: the channel's name and the post's subject in the header, Go to channel, the post with its replies, checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (winpc CDP, main window and Activity window; bundles on linuxlt): the post view an Activity channel item opens (header, Go to channel, card layout by width, deleted reply tombstone, deep link banner, threads channel).
2. activity.rs: each channel item names its post (reply_chain) and whether the channel is threads-layout; unit test.
3. Main.qml: Activity opens a channel item in PostThread (pane mode) beside the feed with the item's message deep-linked; threads channel as a chat; Go to channel to the channel at the post.
4. PostThread: deep link (centre, banner deleted/not found, close), Teams' 720 slot breakpoint (card 88 in, 20 down, time inline), tombstone replies, clickable channel title.
5. --activity-post-test harness, spec, live side by side with Teams on winpc.
<!-- SECTION:PLAN:END -->
