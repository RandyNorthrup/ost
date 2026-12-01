---
id: TASK-0418
title: >-
  Channels: Undo on your deleted post or reply in the channel list and post
  view, as Teams
status: In Progress
assignee:
  - '@t416'
created_date: '2026-12-01T10:19:00Z'
updated_date: '2026-12-01T12:16:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0410 (2026-12-01, Teams desktop 26304 on winpc). After ost-test1 deleted its post "OST TEST 410 deleted post" in OST Test Team > General, Teams' list showed the tombstone with an Undo button after it (message-undo-delete-btn, 14 semibold #4F52B2, 4 after the text; shown while deletionInfo.canBeUndeleted, for your own messages, not Urgent or cross-posted ones). OST's channel list (ChannelPosts) and post view (PostThread) show your deleted post or reply as the tombstone only. Built so far: Undo for messages deleted this session in chats (Conversation) and Discover (DiscoverView), backend undoDeleteMessage; tombstones in the channel list (TASK-0410) and post view (TASK-0409).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Your deleted post or reply in a posts channel's list and post view shows Undo as Teams desktop does (position, style, when it shows), checked side by side
- [ ] #2 Undo brings the message back in both views
<!-- AC:END -->
