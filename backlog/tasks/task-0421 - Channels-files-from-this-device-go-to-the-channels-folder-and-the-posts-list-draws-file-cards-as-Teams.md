---
id: TASK-0421
title: >-
  Channels: files from this device go to the channel's folder, and the posts
  list draws file cards, as Teams
status: In Progress
assignee:
  - '@t421'
created_date: '2026-12-01T13:04:00Z'
updated_date: '2026-12-01T16:45:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture Teams desktop (winpc, CDP) sending a post and a reply with files from this device in OST Test Team > OST test channel 2: folder, SharePoint requests, conflict renames, the message record.
2. api::files: a channel's files go to the channel's folder (thread property channelDocsFolderRelativeUrl on the site it names) through SharePoint REST addStub / StartUpload / ContinueUpload / FinishUpload, "name 1.ext" on a name conflict, the folder made when missing; the record as Teams posts it (serviceName teams, no invite). Unit tests for URLs, names and the record.
3. FileCard: a width-driven layout and Teams' post look (radius 8, no shadow); PostFiles.qml: the file-attachment-grid (8 under the text, one card 320 / container max widths, several in 240 columns, two across from a 1280 wide window).
4. ChannelPosts (post + inline replies) and PostThread (post + replies) draw it under the body; reactions follow it. Card actions open/share/menu as in the chat.
5. Live: OST sends a post and a reply with files in a pop-out; check the files land in the channel folder (not OneDrive), records match Teams'; side-by-side shots of the posts list and the post view against Teams.
6. Clean up the test files (channel folder, OneDrive), keep the posts.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams capture (2026-12-01, winpc CDP, OST test channel 2, posts OST TEST 421 new post / reply): SharePoint REST on the team site, folder = channel thread property channelDocsFolderRelativeUrl ("/sites/OSTTestTeam/Shared Documents/OST test channel 2"):
  POST {site}/_api/web/GetFolderByServerRelativeUrl(@v)/Files/addStub(@fn)?@v='<folder>'&@fn='<name>' (prefer: manualRedirect) -> SP.File UniqueId;
  POST {site}/_api/web/GetFileById('<id>')/StartUpload(uploadId=guid'<new>')?@folder=..&@file=.. with the bytes; ContinueUpload for further chunks; FinishUpload(uploadId,fileOffset=<size>) empty.
  A taken name: addStub 400 "already exists" -> retried as "<stem> 1.<ext>" (up to 50). Missing folder: _api/web/folders/AddUsingPath then addStub again (bundle services-file-upload).
  Record: serviceName "teams", fileUrl/objectUrl = https://host + ServerRelativeUrl (unencoded), siteUrl/baseUrl the site without a slash, itemId/shareUrl/shareId null, permissionScope null; no invite.
- Teams' cards (post list and post view, DOM): file-attachment-grid 8 under the text; one file: 320 card (max-width 190/266/190/266/100% at 480/640/720/947 window widths), card margin 1; several: grid of 240 columns, gap 8, max-width 488 from a 1280 wide window (so two across), one column below. Card: radius 8, 0.67 #E0E0E0 edge, no shadow; head 48.67 #FAFAFA, Main actions W-81.33, Share at W-72.67, More at W-40.67, preview (W-1.33)*9/16. Reactions 17 under the grid.

- Live (testpc2 WSL, OST Test 3, harness --post-files-test --post-files-send=…, 2026-12-01 08:39): OST posted "OST TEST 421 new post with a file from this device, sent by OST" (1796143177477) with OST-TEST-421-ost-post.txt and a reply (1796143187117) with OST-TEST-421-ost-reply.txt and OST-TEST-421-ost-post.txt; the channel folder (Shared Documents/OST test channel 2) holds OST-TEST-421-ost-post.txt, OST-TEST-421-ost-reply.txt and OST-TEST-421-ost-post 1.txt (the taken name numbered as Teams does). Teams on winpc (ost-test1) shows both with Share, ··· and the document previews, as its own.
- OST's posts list draws the cards as Teams: card 9 under the text and 1 in, 320 x 229 (head 48.67, preview 179.25), reply cards 240 wide, 248 apart, two across at 1280.
<!-- SECTION:NOTES:END -->
