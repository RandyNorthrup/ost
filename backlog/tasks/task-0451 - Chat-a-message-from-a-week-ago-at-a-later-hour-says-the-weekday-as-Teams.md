---
id: TASK-0451
title: 'Chat: a message from a week ago at a later hour says the weekday, as Teams'
status: To Do
assignee: []
created_date: '2026-12-02T12:45:00Z'
labels:
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while doing TASK-0450 (2026-12-02). Teams 26304 writes a message header and a call row with its message date format (866788 `r6`), whose weekday rule counts whole days (date-fns differenceInDays): on winpc at 3:35 AM on 12/2 a post from 11/25 8:07 AM reads "Wednesday 8:07 AM". TASK-0450 made the post view (MessageHost.conversationStamp) count that way. A chat's headers (Conversation.stamp) still count calendar days, so a message 7 calendar days back at a later hour than now shows the date ("11/25 8:07 AM") where Teams shows the weekday.

Built so far: the rule itself is in MessageHost.conversationStamp (TASK-0450).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A chat message (and call row) from 7 calendar days back at a later hour than now shows the weekday and time, as Teams does, checked side by side
<!-- AC:END -->
