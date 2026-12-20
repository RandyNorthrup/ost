---
id: TASK-0918
title: >-
  Keep an open edit across thread-window rebuilds (PostThread, ChannelPosts),
  keyed by editingId, as Conversation does
status: To Do
assignee: []
created_date: '2026-12-19T15:43:00Z'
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
- [ ] #1 An edit in progress in a thread window keeps its text, formatting, quote and attachments when the thread gets a new reply, a reaction or a scheduled-list refresh
- [ ] #2 The same holds for an edit in progress in the channel window posts list (ChannelPosts.qml)
- [ ] #3 A QML test (qmltestrunner) covers repro cases 1-3 for PostThread; a red drill shows it fails on main
- [ ] #4 No regression in opening a post thread (TASK-0495/0561 timings) or in its idle memory
<!-- AC:END -->
