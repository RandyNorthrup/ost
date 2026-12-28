---
id: TASK-1030
title: >-
  A channel post with files goes with its subject, headline, banner, reply
  setting and other channels
status: In Progress
assignee:
  - '@close-out-agent'
created_date: '2026-12-23T14:06:00Z'
updated_date: '2026-12-28T02:18:00Z'
labels:
  - compose
  - channels
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's files message (api::files::send_*) carries no post fields, so a new channel post with files can't have a subject, headline, announcement banner, reply setting or other channels: 0.6.4 says so at Send and sends nothing (TASK-1024). Teams posts them together. First measure what Teams sends for one (a post with a subject, a headline and banner, and a file; and one cross-posted), then send the same: the post fields on the files message, the banner picture uploaded first, as the outbox's post path does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured: what Teams sends for a post with a subject, an announcement banner (colour and picture) and a file, and one posted in other channels too
- [x] #2 OST sends a post with files the same way, its fields kept, and Send no longer refuses it
- [x] #3 A post with files that can't go comes back to its box whole (fields and files)
- [ ] #4 Tests and a red drill; checked live in a test team's channel
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One way for posts: a message with files that has a post's fields, other channels or a time is built, posted and scheduled by the code that does it without files.
2. All other messages with files keep their bytes; the test for that is written against main first.
3. A post that can't go comes back to its box whole, its fields and its files.
4. Live in a test team's channel, together with what is left of the measuring (#1).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live 2026-12-24 03:46-03:50 UTC (testpc1, Teams desktop as OST Test 1, OST Test Team > OST test channel; all posts deleted and read back, files recycled and purged):
- A file from this device uploads when it is attached, before Post: SharePoint addStub, StartUpload, FinishUpload into "Shared Documents/<channel>/", then a v2.1 shares read. Post then sends properties.files with that item (itemid, fileUrl, objectUrl, siteUrl, baseUrl, fileChicletState active, version 2).
- Announcement, colour banner: POST chatsvc .../conversations/<channel>/messages, postType "Announcement", properties.subject (the subheading), properties.title (the headline), properties.cards = [{appId "announcement-card", cardClientId "announcement-card-<32 hex>", contentType "application/vnd.microsoft.teams.messaging-announcementBanner", content {colorTheme "5"}}] (Teal = "5"). Answer 201 {"OriginalArrivalTime"}.
- Announcement, picture banner: the picture goes to AMS at Post time, not when the dialog's Done is pressed: POST asyncgw /v1/objects/ {type "pish/image", permissions {<channel>: ["read"]}, sharingMode "Inline"}, PUT .../content/imgpsh (the bytes), then the message POST ~0.5 s later with amsreferences [<object id>] and the card content {imageData {origImage, croppedImage}: {src https://us-api.asm.skype.com/v1/objects/<id>/views/imgpsh_fullsize, imageWidth, imageHeight, imageAltText "", id}}, appName "AnnouncementBanner". subject "" when no subheading.
- Other channels: composer + (Actions and apps) > "Post in other channels" > Post in: This channel / Multiple channels; the + chip opens "Choose channels" (source ticked and greyed, Update). The send is NOT a chatsvc POST: POST csa/amer/api/v1/teams/users/me/crossposts {message (the same message body, postType Standard, no crossPostChannels field inside), parentChannelId, channelIds [<others>], amsStorageLocations {}}, answer 201 {crossPostId, parentMessageId, parentMessageOriginalArrivalTime, failedChannelIds {}}. The file stays in the source channel's folder only (nothing copied to the other channel's folder); the copy in the other channel has its own id.
- Deleting a cross-post asks "Delete this message?" with "Delete it from all 2 channels"; ticked, Teams sends DELETE csa/.../crossposts/<crossPostId> (204) and the post leaves both channels (the source's parent is gone from the list, not "deleted"). A normal post's delete has no confirm (softDelete, "This message has been deleted." + Undo).

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #1 live evidence recorded but the notes don't show a file in the same message as subject/title/cards; confirm from the raw capture. #2 NOT BUILT (ComposeSend still refuses filesWithPost, a7419f442; files.rs sends empty subject/title/cards; no cross-post on the files path). #3 NOT BUILT (files_back_draft has no post fields). #4 NOT BUILT.

Backlog collection 2026-12-25 (meetx): not a duplicate of TASK-1024 (a post coming back to its box keeps its fields); this one is a new post with files sent with them. Both stay.

Built so far (#1219): 2026-12-28, together with the scheduling of messages with files.
- #2: a_posts_files_go_with_each_of_its_fields (subject, headline, banner in a colour and as a picture, reply setting, Threads subject), a_post_with_files_goes_once (one cross-post call and nothing else), and in QML test_files_go_with_a_posts_fields, test_a_posts_files_go_with_its_fields and test_files_go_with_a_threads_subject. A message with files alone goes out with the same bytes as before (a_message_with_files_alone_is_the_same_bytes_as_ever, green on main's code first).
- #3: a_files_message_comes_back_whole, a_failure_at_each_step_says_whether_it_may_have_gone, a_channel_post_that_comes_back_keeps_its_post_fields and test_a_post_that_couldnt_go_is_back_whole.
- #4 is open for the live look only. Tests and drills are there: in our own run of 6738 tests with none red, five changes put in together turned exactly the eight tests red that were named before, two of the changes for this task (the Threads subject lost, the cross-post's status lost). More drills, one for each step, are listed as red in the report of the cloud agent that wrote the code; that run came before the last rebases.
- #1 stays open: the notes above don't show a file in the same message as a subject, a headline and a banner. That is still to be read from Teams.

What it does: such a post is sent once and never waits in the outbox. Other channels together with a time are refused, as Teams doesn't offer that; so are an app's card with files, and a Loop component with files and a post's fields.

Known limits: a channel that a cross-post couldn't reach isn't named, with files or without. A post that comes back to a box where another post is being written keeps only the newer one's fields.

About the drill with the cross-post's status lost: the note written before the run said that a_failure_at_each_step_says_whether_it_may_have_gone would fail at a 429, with "may have gone" where it hadn't. It fails at the 503 instead, the other way round: without a status OST takes every failure for "not gone", so a post that may have reached the channels would come back as if it hadn't. The 429 case reads the same with and without the status there; the lost 429 itself is caught by a_post_with_files_goes_once.

Also for #3 (2026-12-28, after the review of #1219): a message kept for its channel's box has to be there when you come back, too.
- A half-written post, or one that couldn't go while another chat was open, came back without its subject, headline, banner, reply setting and other channels when you came to its Posts channel from a chat or a Threads channel; the box's next save, 0.4 s later, took them out of the draft as well. From another Posts channel it was right. Cause: the box asked the open channel's layout, which still is the last chat's while the chat changes. Now the kept draft itself says what it is. Measured on main 2f6a9b293 with the real Conversation.qml on stand-in backends, not in a running OST.
- A Threads channel's subject wasn't kept with the draft at all: one typed by hand, or back with a message that couldn't go, was gone after opening another chat. It is kept now, also after a restart.
- 0.6.11 has the same condition and the same order of the chat and its layout in its code (since 0.6.4); read, not run there.
- Tests: test_a_kept_post_comes_back_from_anywhere (the four ways, each a second after coming back) and test_a_threads_subject_is_kept_with_its_draft.
<!-- SECTION:NOTES:END -->
