---
id: TASK-0918
title: >-
  Keep an open edit across thread-window rebuilds (PostThread, ChannelPosts),
  keyed by editingId, as Conversation does
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-19T15:43:00Z'
updated_date: '2026-12-20T19:53:00Z'
labels:
  - chat
  - channels
  - qml
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A thread window (PostThread.qml) and the channel window posts list (ChannelPosts.qml) build their replies and posts as plain arrays, so any change to them makes the Repeater recreate every delegate. The edit Loader of the message being edited (keyed by thost.editingId / host.editingId) is then made again and its onLoaded loads the original message into a new ComposeBox: whatever you had typed in the edit is lost. Conversation.qml does not lose it, because its rows are a keyed model changed in place (TASK-0457, rowStore). Teams keeps an open edit while the thread updates.

Found by Codex on #504 (pbjorklund), whose second, localized publication of window_scheduled_json is one more such rebuild; the behaviour itself is on main.

Repro (thread window of a channel post, editing one of your replies or a scheduled reply):
1. Another person replies to the thread while you edit: the edit resets.
2. Someone reacts to any reply in the thread while you edit: the edit resets.
3. The scheduled-messages list refreshes while you edit a scheduled reply (window opened, a roamed draft from another device, or after #504 the localized republish a few seconds after load_window_scheduled): the edit resets.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An edit in progress in a thread window keeps its text, formatting, quote and attachments when the thread gets a new reply, a reaction or a scheduled-list refresh
- [x] #2 The same holds for an edit in progress in the channel window posts list (ChannelPosts.qml)
- [x] #3 A QML test (qmltestrunner) covers repro cases 1-3 for PostThread; a red drill shows it fails on main
- [x] #4 No regression in opening a post thread (TASK-0495/0561 timings) or in its idle memory
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A keyed-rows helper (desktop/qml/keyed_rows.js, after Conversation's rowStore, TASK-0457): a ListModel of {rowKey, rowRev} kept in step with an array by message id, changed in place, the messages in a Map. Node test desktop/tests/keyed_rows.test.mjs.
2. PostThread.qml: the replies Repeater takes the keyed model; each delegate reads its reply from the store by key, again when rowRev goes up.
3. ChannelPosts.qml: the posts ListView and each card's shown-replies Repeater the same.
4. QML tests: tst_post_thread_edit_keep.qml (repro cases 1-3), red-drilled against main; tst_channel_posts_edit_keep.qml for the posts list.
5. A check that opening a post thread is no slower (TASK-0495/0561 timings) and idle memory is unchanged.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-20 (compose agent):
- keyed_rows.js keeps a Repeater's rows by message id, as Conversation's rowStore does. PostThread's replies, ChannelPosts' posts and each post card's shown replies use it.
- tst_post_thread_edit_keep.qml covers repro cases 1-3. Red drill: against main's PostThread.qml all three fail ("Compared values are not the same": a new ComposeBox each time); with the change they pass. Node test: keyed_rows.test.mjs (6 cases).
- A ChannelPosts QML test hangs in the offscreen stand-in setup as soon as the list has posts, on main too (qmltestrunner never prints its first line and is killed at 120 s). It is left out; ChannelPosts uses the same helper.

- The ChannelPosts hang was the QML test stand-ins (TASK-0923, #801), not ChannelPosts. With #801: tst_channel_posts_edit_keep.qml (a post and a reply being edited, while a reply, a new post, a reaction and the scheduled list come) passes with the change. Against main's ChannelPosts.qml both cases fail (a new ComposeBox each time). It needs #801 on main to run in CI.

AC #4, 2026-12-20 19:15 UTC, linuxlt as ost-test1 (perf profile spatest), cold launches, all valid:
- Builds (GitHub): main 655ce1c6f + #796, build id 213e66b1…; branch = the same + TASK-0918 6b1a2bbcb, build id 0cbe7603….
- open_thread (the post with 30 replies in OST Test Team / OST test channel): main 199, 195, 180, 193 ms (median 194); branch 156, 182, 189, 175 ms (median 178.5).
- Idle 300 s after the thread open: main PSS 318.3 MB, CPU 0.28%; branch PSS 315.1 MB, CPU 0.07%.
AC #2, live, 19:51 UTC:
- ost-test1 in OST (the branch build) on linuxlt posted "OST TEST 918 edit keep …" in OST Test Team / OST test channel and started editing it in the posts list. Text was put in the edit box (not sent) and the box marked.
- ost-test2 replied to the post with the CLI probe examples/list_slices.rs (a command-line client, not OST), on linuxlt.
- The reply reached test1 by push. The edit box was the same one, with its text and the post still being edited.
- The reply and the post were deleted afterwards.
- (Tries 1-3 failed in the script: the channel lookup, then reaching winpc's WSL. No app fault; each try's post was deleted.)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An edit open in a post's thread window (PostThread) or in the channel's posts list (ChannelPosts) now keeps what was typed while the thread or channel changes: a new reply, a reaction, or the scheduled list read again.

Why: the replies and posts were plain arrays as their views' models, so any change made every delegate again. The message being edited then came back as it was sent. Conversation already keeps its rows by id (rowStore, TASK-0457).

Changes:
- desktop/qml/keyed_rows.js: a ListModel of {rowKey, rowRev} kept in step with an array by message id and changed in place, the messages in a Map. A row that stays keeps its delegate; a changed row reads its message again (rowRev); only rows that came or went are added or removed.
- PostThread.qml: the replies Repeater uses it.
- ChannelPosts.qml: the posts ListView and each card's three shown replies use it.

Tests:
- desktop/tests/keyed_rows.test.mjs: Node, 6 cases.
- tst_post_thread_edit_keep.qml: repro cases 1-3. All fail on main's PostThread.qml.
- tst_channel_posts_edit_keep.qml: a post and a reply being edited. Both fail on main's ChannelPosts.qml. It needs #801's stand-ins.
- ghbuild qmllint and clippy.

Measured (2026-12-20, linuxlt, ost-test1):
- open_thread, cold: median 178.5 ms on the branch against 194 ms on main.
- Idle PSS after the open: 315.1 MB against 318.3 MB.
- Live: a reply by push from another account (OST Test 2, by a CLI client) left an open edit in the posts list and its text as they were.
<!-- SECTION:FINAL_SUMMARY:END -->
