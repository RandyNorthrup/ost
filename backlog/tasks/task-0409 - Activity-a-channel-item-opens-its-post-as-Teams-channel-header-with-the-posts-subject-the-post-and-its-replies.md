---
id: TASK-0409
title: >-
  Activity: a channel item opens its post as Teams (channel header with the
  post's subject, the post and its replies)
status: Done
assignee:
  - '@t409'
created_date: '2026-11-30T07:13:00Z'
updated_date: '2026-12-01T08:18:00Z'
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
- [x] #1 A channel activity item (reply, mention, reaction) opens beside the feed as Teams' post view: the channel's name and the post's subject in the header, Go to channel, the post with its replies, checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (winpc CDP, main window and Activity window; bundles on linuxlt): the post view an Activity channel item opens (header, Go to channel, card layout by width, deleted reply tombstone, deep link banner, threads channel).
2. activity.rs: each channel item names its post (reply_chain) and whether the channel is threads-layout; unit test.
3. Main.qml: Activity opens a channel item in PostThread (pane mode) beside the feed with the item's message deep-linked; threads channel as a chat; Go to channel to the channel at the post.
4. PostThread: deep link (centre, banner deleted/not found, close), Teams' 720 slot breakpoint (card 88 in, 20 down, time inline), tombstone replies, clickable channel title.
5. --activity-post-test harness, spec, live side by side with Teams on winpc.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: Activity's onOpenItem sent every item to backend.selectChat, so a channel item opened the channel under the actor's name; PostThread (Teams' channel L2) already existed for "See details", Followed threads and the pop-out.

- Teams research (winpc, Teams 26304, ost-test1, CDP on the main window and the Activity window; 26304 bundles on linuxlt): a channel item opens the channel L2 on its reply chain beside the feed (header: team picture, channel title button, post subject; main window: Go to channel, Open conversation in new window, divider, Copilot, Find in post, More = Unfollow / View Copilot history; the Activity window, a secondary window, has no Go to channel or pop-out). The item's message is the deep link (MessagePane _handleDeepLinking): LOADED scrolls it to the centre, DELETED queues the banner "This message has been deleted." (messages_deleteSingleMessage), NOTFOUND "Unable to find the message". Runway padding by slot-container width: 16 in / 7 down, or 74 in / 20 down at 720+ (main window view 832 wide: card 88 in, 656). Wide: times on the name's line (post 21.8 / +10, reply 9.4 / +8, reply text 28 down). Deleted reply = tombstone only (48 in, 9 down, 38 tall). Last read line 16 tall, divider after it +8 (timestampDividerWithExtraTopPadding). Threads channel: header over the thread as a chat with Send to: thread only. Go to channel opens Chat on the channel at the post.
- OST: activity.rs reply_chain / threaded; Main activityPostView + activityChat; PostThread deeplinkId, banner, wide layout, tombstones, Last read, channel title button; ChannelPosts holds a shown post while the channel loads; messages.rs keeps others' deleted messages as tombstones in a posts channel's reply chain and drops resent duplicates (same sender + clientmessageid, Teams shows one: OST threads test had two "Looks good" stored).
- Tests: activity::tests::channel_items_name_their_post, messages::tests::others_deleted_messages_are_post_thread_tombstones and resent_messages_show_once, backend tests::post_threads_are_told_from_windows. Harness --activity-post-test (and --thread-reply-send, used to post "OST TEST 409 reply for the Activity post view" as OST Test 3 in OST Test Team > General).

- Live (2026-11-30, linuxlt ost-test1, --activity-post-test, final head): header General / Design review with Go to channel, card [88,20,657] wide and [30,7,607] narrow, post name 21.8 with the time at +10, replies 9.4 / +8 / text 28 (narrow 8 / 25.1 / 42.2), tombstone 38 tall with no divider, Last read 16 + divider 24, deep link shown (centred), deleted (banner "This message has been deleted."), missing (banner "Unable to find the message", before tombstones were kept), threads channel as a chat with one reply (resend dropped), Go to channel to Chat on General at the post. Teams (winpc main window 832 view; Activity window 666) gave the same values.
- Unverified: Teams' deep-link highlight in a thread longer than the view; wide offsets of grouped replies. Follow-up TASK-0410: tombstones in the channel list (L1).

- Codex review on #128 (rounds 746d5051 to e7449874, each fixed and re-checked live with --activity-post-test): Attendance card; threads thread read marking and Last read; Forward selection guard (feed and app rail); Go to channel clears Chat subviews and the channel's tab / post details; older thread pages (up to 4 more); file cards, bot suggested actions, agent meetings and Add agent act on the Activity thread's channel; reply box and attachments reset per thread; threads deep link; shared post threads ref-counted per view; Ctrl+F only while shown; overlays over the thread chat; Show message and Copilot sources go to the thread chat; the thread chat has its own (channel-empty) roster. Follow-up TASK-0413: channel @mention member suggestions (no channel roster anywhere in OST).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An Activity channel item (reply, mention, reaction) now opens beside the feed as Teams' post view, not the channel under the actor's name.

- Header: the team picture, the channel name (a button to the channel) over the post's subject; Go to channel, Open in new window, Copilot, Find in post, More.
- The post and its replies with the item's message deep-linked: centred when there; Teams' banner "This message has been deleted." / "Unable to find the message" (with Close notification) when not.
- Teams' 720 slot breakpoint: wide, the card 88 in and 20 down with times on the name's line; narrow, 30 in and 7 down, stacked.
- Deleted replies are tombstones (no divider over them). The "Last read" line sits before the first reply after the last read, and the day divider after it gets 8 more at the top.
- A threads channel's item shows its thread as a chat under the header.
- Go to channel opens Chat on the channel at the post.

Data: activity items carry reply_chain/threaded; a posts channel's reply chain keeps everyone's deleted messages as tombstones; resent duplicates (same sender and clientmessageid) show once.

Tests: activity::tests::channel_items_name_their_post, messages::tests::others_deleted_messages_are_post_thread_tombstones and resent_messages_show_once, desktop tests::post_threads_are_told_from_windows. Harness --activity-post-test. Checked side by side with Teams desktop 26304 on winpc (main window and Activity window). Follow-up TASK-0410 (tombstones in the channel list). PR #128.

Follow-ups: TASK-0410 (tombstones in the channel list), TASK-0413 (channel @mention members).
<!-- SECTION:FINAL_SUMMARY:END -->
