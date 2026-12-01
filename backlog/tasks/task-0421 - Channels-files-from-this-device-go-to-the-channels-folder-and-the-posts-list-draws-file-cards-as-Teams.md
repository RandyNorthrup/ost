---
id: TASK-0421
title: >-
  Channels: files from this device go to the channel's folder, and the posts
  list draws file cards, as Teams
status: To Do
assignee: []
created_date: '2026-12-01T13:04:00Z'
updated_date: '2026-12-01T13:04:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0417 (2026-12-01). A file from this device attached to a channel reply (OST TEST 417 in OST Test Team > OST test channel 2) was uploaded to the sender's OneDrive (Microsoft Teams Chat Files): api::files::upload_for_chat always uses /me/drive, for channels too. Teams keeps a channel's files in the team's SharePoint site, in the channel's folder (the channel's Shared tab, which OST already reads: 85a6cafe). Also, the posts list (ChannelPosts/PostBody) and the post view (PostThread) draw no file card for a post or reply that carries files; Teams shows the file card under the text (seen on winpc for the same reply). Built so far: file cards in a chat's messages (Conversation); the Shared tab as the channel's SharePoint folder.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A file from this device sent in a channel post or reply goes to the channel's folder as Teams' does, checked against a file Teams sends
- [ ] #2 The posts list shows a post's and a reply's file cards as Teams desktop does, checked side by side
- [ ] #3 The post view shows a post's and a reply's file cards as Teams desktop does, checked side by side
<!-- AC:END -->
