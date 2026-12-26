---
id: TASK-1166
title: >-
  A channel post or reply whose delete is refused says so, as Teams' "Failed to
  delete."
status: To Do
assignee: []
created_date: '2026-12-25T18:51:00Z'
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
- [ ] #1 A channel post whose delete the service refuses shows "Failed to delete." under it in the channel window, as Teams' channel post
- [ ] #2 The same for a reply in a post thread window and for a post in Discover
- [ ] #3 Deleting it again clears the notice; a delete that succeeds shows none
- [ ] #4 A test per view drives a refused delete through delete_failed and reads the notice, and fails if the view stops listening
<!-- AC:END -->
