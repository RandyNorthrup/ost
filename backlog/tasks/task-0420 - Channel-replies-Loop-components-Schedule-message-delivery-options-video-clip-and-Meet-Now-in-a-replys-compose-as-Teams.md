---
id: TASK-0420
title: >-
  Channel replies: Loop components, Schedule message, delivery options, video
  clip and Meet Now in a reply's compose as Teams
status: To Do
assignee: []
created_date: '2026-12-01T13:04:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0417 (2026-12-01, Teams desktop 26304 on winpc). Teams' reply compose in a posts channel (Reply in thread under a post) has a Loop components button, and its Actions and apps (+) menu starts with Schedule message, Set delivery options, Record video clip and Meet Now before the apps. OST's reply boxes (the posts list's, the post view's and a thread pane's) offer none of these: backend.sendThreadReply carries no Loop component, schedule or importance, so ChannelPosts sets loopHost false and deliveryOptions false (the post view's box shows Loop but drops it on send). Built so far: the reply compose itself (TASK-0417, ChannelPosts replyBoxComponent); Loop, schedule, delivery and clips in a chat's or channel's own compose (Conversation.sendCompose).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A channel reply's compose shows Teams' Loop components button and its + menu lists Schedule message, Set delivery options, Record video clip and Meet Now, checked side by side with Teams desktop
- [ ] #2 Each of them works from a reply as in Teams (the Loop component, the scheduled time, the importance and the clip go with the reply in its thread)
<!-- AC:END -->
