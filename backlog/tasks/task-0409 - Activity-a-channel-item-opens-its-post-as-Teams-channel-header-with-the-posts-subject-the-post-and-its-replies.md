---
id: TASK-0409
title: >-
  Activity: a channel item opens its post as Teams (channel header with the
  post's subject, the post and its replies)
status: To Do
assignee: []
created_date: '2026-11-30T07:13:00Z'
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
