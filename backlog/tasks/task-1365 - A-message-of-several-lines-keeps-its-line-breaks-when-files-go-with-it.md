---
id: TASK-1365
title: A message of several lines keeps its line breaks when files go with it
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-28T00:27:00Z'
updated_date: '2026-12-28T10:44:00Z'
labels:
  - bug
  - compose
  - files
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code on 2026-12-28 (main 65f3c5324), seen before by the cloud agent that built TASK-1030; not run and not looked at in Teams.

A message whose text has no formatting goes with its files as plain text (ComposeSend.plan's "files" path: sendFiles, and sendChatWindowFiles in a chat's own window). api::files::send_with_files and send_with_files_marked (src/api/files.rs) escape the text and put it in one <p>, its line ends left as they are. HTML shows a line end as a space, so the message can arrive as one run-on line. The same text without files keeps its lines: it goes through outbox::plain_html (src/api/outbox.rs), which writes <br>. With TASK-1030's change a post with files that has a subject, a banner or a time takes that way too.

Older than TASK-1030, the same in the released versions. TASK-1074 was this fault in teams-cli's own sends.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A message of three lines with a file arrives in Teams with its three lines, from a chat's box and from a chat's own window; looked at in Teams on a test account
- [ ] #2 The same with a delivery option set
- [x] #3 A test of the HTML sent for a text of several lines with files, red without the fix; a text of one line goes as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Write the text sent with files as the same text without files is written.
2. A test of the HTML sent.
3. Look at it in Teams on a test account, in a chat and in a channel.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1266): 2026-12-28, #3. api::files::send_with_files and send_with_files_marked write the text with outbox::plain_html, as the same text without files is: a <br> for each line end. A text of one line goes as before. A chat's own window and a message with a delivery option use the same two functions.
Test: a_text_of_several_lines_keeps_them_with_files (src/api/files_net_tests.rs), red without the fix.

Open: #1 and #2, the look in Teams on a test account.
<!-- SECTION:NOTES:END -->
