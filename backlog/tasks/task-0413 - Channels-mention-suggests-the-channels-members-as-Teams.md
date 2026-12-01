---
id: TASK-0413
title: 'Channels: @mention suggests the channel''s members as Teams'
status: To Do
assignee: []
created_date: '2026-12-01T08:18:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0409's Codex review (PR #128). OST's channel compose suggests only the channel, the team and tags: Conversation's ComposeBox turns the people directory off in channels (mentionDirectory: !isGroup && !isChannel, "Teams suggests only the members in group chats and channels"), but the members it would suggest are empty for a channel because backend load_chat_members skips @thread.tacv2 threads and the "chatMembers" events request refuses channels ("Not a chat"). The same applies to a threads channel's thread opened from Activity (activityChat, ownRoster) and Followed threads. Built so far: nothing loads a channel's roster; research Teams' channel mention source (team / channel members) first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Typing @ and a name in a channel's compose (posts and threads, the channel view, Activity's post view and Followed threads) suggests the channel's members as Teams desktop does, checked side by side
<!-- AC:END -->
