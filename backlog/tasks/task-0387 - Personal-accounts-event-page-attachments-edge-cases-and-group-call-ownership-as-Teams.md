---
id: TASK-0387
title: >-
  Personal accounts: event page, attachments edge cases and group-call
  ownership, as Teams
status: To Do
assignee: []
created_date: '2026-11-29T18:44:00Z'
labels:
  - personal-accounts
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups left by PR #87 and #93: the personal event page is still the work (Outlook-style) page; videos sent through Attach media go as plain files; the Files tab Upload button and files in a group chat weren't checked live; an outgoing group call from the chat's creator fails with 409/5704 (Teams web fails too, so check whether it's the test chat).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A personal account's meeting event page matches Teams for personal use's
- [ ] #2 Attach media sends a video the way Teams free does (captured first)
- [ ] #3 The Files tab's Upload and files in a personal group chat work as in Teams (checked live)
- [ ] #4 Group calls from a personal group chat work for every member as in Teams, or the 409 is shown to be a property of the test chat and documented
<!-- AC:END -->
