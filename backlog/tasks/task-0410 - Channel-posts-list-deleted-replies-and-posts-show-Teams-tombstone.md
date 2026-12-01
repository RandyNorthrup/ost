---
id: TASK-0410
title: 'Channel posts list: deleted replies and posts show Teams'' tombstone'
status: Done
assignee:
  - '@t410'
created_date: '2026-12-01T05:22:00Z'
updated_date: '2026-12-01T11:29:00Z'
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
- [x] #1 A deleted reply or post in a posts-layout channel's list shows Teams' tombstone (text, position, no picture or name), checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams desktop's L1 tombstones on winpc (pop-out of OST Test Team > General): a deleted reply and a deleted post.
2. Keep others' deleted messages in a channel's timeline (read_timeline_page) and in a posts channel's list (load_messages, channel windows); a threads channel still drops them.
3. ChannelPosts: reply tombstone row (48 in, no picture/name/time, 38 tall) and post tombstone (header kept, trash can + italic text, no subject/reactions); no menus on tombstones.
4. Unit tests; live check side by side with Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams desktop 26304 (winpc, pop-out of OST Test Team > General, CDP DOM): a deleted reply in L1 is only data-tid=message-tombstone, italic 14/20 #242424, 48 in, in a 30 row (text 5 down) with 8 to the next row: no picture, name or time; no menu on right-click.
- A deleted post (yours and OST Test 3's, "OST TEST 410 …") keeps its header (32 px picture, name, time); a 44 row under it holds the 20 px trash can (18, 76, #616161) and the italic text at 58; no subject, reactions or hover bar; the post ends at 108, then its replies and Reply in thread. Yours also shows Undo, which OST does not draw yet.
- Cause: read_timeline_page made tombstones only for post threads (TASK-0409); load_messages dropped every deleted message not deleted here, and ChannelPosts drew deleted replies with their header.
- Fix: keeps_tombstones (channels and post threads), channel_keeps_tombstones (posts channels, not threads channels) for the main list and channel windows; a layout answer that flips it reloads. ChannelPosts tomb rows for replies and posts.
- Test data: --tombstone-seed as OST Test 3 posted "OST TEST 410 post deleted with no replies" and "OST TEST 410 post deleted after a reply" (+ "OST TEST 410 reply under a deleted post") and deleted both posts; ost-test1 posted and deleted "OST TEST 410 deleted post" from Teams on winpc.
- Live (linuxlt, OST as ost-test1, --tombstone-mention-test): the four tombstone posts match Teams (Design review's deleted reply, the two OST Test 3 posts, ost-test1's post).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A posts channel's list shows Teams' tombstones for deleted replies and posts.

Changes:
- api::messages::keeps_tombstones: a channel's timeline keeps others' deleted messages (tombstone_of), as a post thread did.
- backend: load_messages/load_thread keep them for a posts channel and its window (channel_keeps_tombstones); threads channels and chats still drop them; check_channel_layout reloads when the layout answer flips it.
- ChannelPosts: reply tombstone (48 in, no picture/name/time, 38 tall); post tombstone (header kept, trash can + italic text in a 44 row, no subject/reactions); no menus on tombstones.
- Harness --tombstone-seed / --tombstone-mention-test.

Tests: keeps_tombstones and channel_keeps_tombstones unit tests; live side by side with Teams desktop 26304 on winpc.
Not built: Undo on your own deleted post or reply (Teams shows it after the tombstone).
<!-- SECTION:FINAL_SUMMARY:END -->
