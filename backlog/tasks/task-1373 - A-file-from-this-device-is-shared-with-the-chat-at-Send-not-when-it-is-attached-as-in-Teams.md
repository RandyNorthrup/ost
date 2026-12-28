---
id: TASK-1373
title: >-
  A file from this device is shared with the chat at Send, not when it is
  attached, as in Teams
status: In Progress
assignee:
  - '@close-out-agent'
created_date: '2026-12-28T02:33:00Z'
updated_date: '2026-12-28T02:59:00Z'
labels:
  - compose
  - files
  - privacy
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-0618 a file attached from this device uploads at once, and the upload also shares it: the chat's other members get write access (an invite) before anything is sent. Someone who attaches a file and never sends it has shared it. Only on main: up to 0.6.11 the upload starts at Send. It has to be fixed before the next feature release.

Teams uploads at attaching and shares at Send (read in the code of 26334, 2026-12-28, not seen live):
- The upload service (services-file-upload) has no invite, link or permission call, and the finished upload carries no share link (uploadFile in data-resolvers-browser-files).
- At Send, getMessageWithFileShareLinks invites the chat's other members for each file without a link, before the message is posted. When the invite fails, the send fails.
- While the file is still in the box, the file card makes a link by itself only in a chat with people from outside the organisation, when the default link is the organisation's: a link for specific people, made with an empty list of people, so it opens the file for nobody yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a chat, attaching a file from this device uploads it and shares it with nobody: no invite and no link for the chat goes out before Send
- [ ] #2 Send shares each such file with the chat's other members, once every file is uploaded and before the message is posted, and puts the link in its record; a scheduled message, a reply, a chat's own window and an edit's new files do the same
- [ ] #3 If the chat's members can't be read, or an invite fails, nothing is sent: the box keeps its text and files, nothing is uploaded again, and OST says that the files couldn't be shared
- [ ] #4 Removing the file, closing the box or never sending shares nothing
- [ ] #5 Tests for each point; the one for the first is red on the code before; the spec's line about it is corrected
- [ ] #6 Seen live with two test accounts: attached and not sent, the other account has no access to the file; sent, it opens it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The upload and the sharing are two steps in the engine; attaching does the first only.
2. Send and an edit upload everything, then share everything, then post.
3. What cannot be shared stops the message, for a file from the cloud too.
4. Spec, tests and drills.
5. A live look with two test accounts.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in the code of Teams 26334 (2026-12-28, not seen live):
- A failed look-up of the members (getUsersForShareLink) or a failed invite (shareFiles) stops the send. Single people who couldn't be added don't: Teams logs them and posts. In a channel a failed share is only logged.
- One invite for specific people names at most 100 (inviteApiUserPayloadLimit, 100 in all nine configurations); the rest is left out.
- For a failed share at Send there is no text of Teams' own. "Failed to share the file" belongs to the quick-share dialog.

In OST:
- The card in the box shows the file's name and its progress; it needs no link. The link is read when a sent message's file is opened.
- An unreadable member list counted as an empty one: the message went out with a file shared with nobody (0.6.11 too, read in its code, not run). A file from the cloud did the same.
- Only the first 50 members were invited, without a word (0.6.11 too).
- A member Graph has no record of (404) holds nothing up.
- A file uploaded for a try that failed and then removed from the box stays in OneDrive, as before; it is shared only if that try got as far as sharing it.
<!-- SECTION:NOTES:END -->
