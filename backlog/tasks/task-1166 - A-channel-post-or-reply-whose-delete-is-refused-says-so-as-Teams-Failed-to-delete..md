---
id: TASK-1166
title: >-
  A channel post or reply whose delete is refused says so, as Teams' "Failed to
  delete."
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-25T18:51:00Z'
updated_date: '2026-12-27T21:31:00Z'
labels:
  - channels
  - messaging
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the service refuses the delete of a channel post or reply (a chat-service hold, a network error), OST puts the post back without a word: ChannelWindow.qml, PostThread.qml and DiscoverView.qml call Backends.chat.deleteMessage and nothing in them listens to delete_failed. Only Conversation.qml (chats) marks the message.

Teams 26334 shows the failure on channel posts too: the channel post component (hashed-assets 70380, the failure-state hook that records panelType Channel) turns a post with deleteFailed into the failure state Delete and shows messaging:message_failure_delete, "Failed to delete." (k3x3j17o6), with its retry buttons; a targeted post gets the same text. Found 2026-12-25 while reading why a chat-service hold refused deletes.

Main only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A channel post whose delete the service refuses shows "Failed to delete." on its name line in the channel window, as Teams' channel post
- [x] #2 The same for a reply in a post thread window and for a post in Discover
- [x] #3 Deleting it again clears the notice; a delete that succeeds shows none
- [x] #4 A test per view drives a refused delete through delete_failed and reads the notice, and fails if the view stops listening
- [ ] #5 In the running app, a delete that is really refused shows "Failed to delete." on a channel post and on a grouped reply, and a screen reader says it once
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. MessageHost, which every view has, keeps the ids of refused deletes; the chat's own list goes
2. "Failed to delete." on the name line of posts and replies: channel, thread window, Discover
3. A test per view, with drills
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
MessageHost.qml keeps the refused ids (deleteFailedIds, deleteFailed, clearDeleteFailed), moved there from Conversation.qml: a new attempt, or a delete made in another view, takes the mark off. A chat's "Delete failed" looks as before.

Place and look are read from Teams 26334's code (hashed-assets 70380), not seen live: the text is the first thing in the status bar of the post's header row, beside the time and before Edited, small, colorPaletteRedForeground3, no icon. DeleteFailedNotice.qml draws it. A reply grouped under the one before it has no name line, so the text gets a line of its own there, as Edited does. This is why criterion 1 says "on its name line" and no longer "under it".

A refusal is read out once, "Message deletion failed. Please try again", by the view that asked for the delete (Teams' useMessageDelete, one hook for chats and channels). OST's chats said nothing there either and do now.

Teams also offers Retry and Cancel with it: a task of its own.

Discover's menu for a post has no Delete, as in Teams; the notice shows there when the post was deleted from another view.

Tests: desktop/tests/tst_delete_failed_notice.qml, 6 tests (8 with the harness's own two): the menu's Delete, the refusal, deleting again, a second refusal, success and Undo, for a post and two replies in the channel and the thread window, for the replies and the post in Discover, and for a chat's message. Drills: without the listener all 6 fail; without the line of its own for a grouped reply only the tests of the views concerned fail (channel and thread window, or Discover); when a new attempt leaves the text, 4 fail; when every open view reads the refusal out, or the chat doesn't, one each. Pictures of the three views taken in the test look right.

All QML tests pass under Qt 6.10.2 without a binding loop, the desktop's Rust tests too (cloud run, 2026-12-27).

Built so far: A refused delete of a channel post or reply says "Failed to delete." beside its time in the channel, a thread's window and Discover, and is read out once.
Open: the live look; the service has to refuse a delete for it.

2026-12-27: #5 is the live look these notes name as open. The tests raise the refusal themselves, so the way from a real refusal to the text is what they don't prove.
<!-- SECTION:NOTES:END -->
