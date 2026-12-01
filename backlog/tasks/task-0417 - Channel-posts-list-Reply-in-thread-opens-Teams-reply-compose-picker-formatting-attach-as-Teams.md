---
id: TASK-0417
title: >-
  Channel posts list: Reply in thread opens Teams' reply compose (@ picker,
  formatting, attach) as Teams
status: To Do
assignee: []
created_date: '2026-12-01T10:19:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0413 (2026-12-01, Teams desktop 26304 on winpc). In a posts channel's list (L1), Teams' "Reply in thread" under a post opens its simplified compose in place: the editor with Format, Emoji, Attach, Loop, Copilot, + and Send, "Shift+Enter starts a new line." under it, and the @ picker (people, team, channels, tags, Add agent, Share contact). OST's ChannelPosts shows a plain TextArea with a send button there (replyInput), so @ opens no picker and there is no formatting or attaching in L1. Built so far: a plain reply box that sends text and a bot's suggested-action mention (ChannelPosts replyInput, onPendingSuggestionChanged); the channel's people for @ (TASK-0413, ComposeBox.mentionChannel).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reply in thread in a posts channel's list opens a compose matching Teams desktop's (toolbar, hint line, size and position), checked side by side
- [ ] #2 Typing @ in it suggests what Teams' does (the channel's people, team, channels, tags)
- [ ] #3 Sending from it posts the reply in that post's thread, with formatting and attachments
<!-- AC:END -->
