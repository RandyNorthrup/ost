---
id: TASK-1226
title: >-
  What a draft can't hold at a refused sign-in's restart is said on the sign-in
  page
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-26T22:01:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1188 restarts OST into the sign-in page after a refused sign-in. A message that comes back while that restart waits keeps its text: it is merged into its chat's drafts file for the next start. What a draft can't hold is lost there without a word:
- its files (kept only in memory, for the chat's box);
- an edit that couldn't be saved (edit drafts are in memory only);
- and the status that names them is shown only before the restart.

Two related gaps:
- A message still uploading its pictures is dropped silently when the same account signs in again (the session check before it is sent).
- The status for a message with files says "It's back in its box when you open the chat", which isn't true once a restart follows.

The smallest honest answer: one line on the sign-in page after the restart, from a private note without content.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a refused sign-in's restart, the sign-in page says which chats had files or an edit that couldn't be kept (chat names and counts, never the message's content)
- [ ] #2 What it says comes from a private 0600 note in the profile's state folder, written as those parts came back, and the note is deleted once shown; another account's sign-in shows none of it and removes it
- [ ] #3 A message still uploading its pictures when the same account signs in again is given back to its chat's box or draft, never dropped silently
- [ ] #4 The status for a message given back with files says what is true when a restart follows
- [ ] #5 Tests cover the note's write, show and delete, its lack of content, and another account's sign-in
<!-- AC:END -->
