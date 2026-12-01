---
id: TASK-0410
title: 'Channel posts list: deleted replies and posts show Teams'' tombstone'
status: To Do
assignee: []
created_date: '2026-12-01T05:22:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-0409 (2026-11-30). In Teams desktop 26304 (winpc, ost-test1) OST Test Team > General shows OST Test 3's deleted reply under the "Design review" post as "This message has been deleted." (italic, no picture or name) in the channel's list (L1), as it does in the post view. OST's channel load (backend reload_messages: deleted_here filter, and view_of dropping others' deleted messages) drops it, so the post shows no tombstone there. Built so far: TASK-0409 keeps tombstones in a posts channel's post thread (api::messages::tombstone_of, PostThread's tombstone row); the channel list does not use them yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A deleted reply or post in a posts-layout channel's list shows Teams' tombstone (text, position, no picture or name), checked side by side with Teams desktop
<!-- AC:END -->
