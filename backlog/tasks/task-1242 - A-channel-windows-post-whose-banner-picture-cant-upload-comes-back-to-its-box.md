---
id: TASK-1242
title: >-
  A channel window's post whose banner picture can't upload comes back to its
  box
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-27T01:53:00Z'
labels:
  - compose
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A new post written in a channel's own window (Pop out channel) with an announcement's banner picture is lost when the banner can't upload: the window's box has let go of it, the status line says only that the picture couldn't upload, and nothing of the post is kept.

The main window's post comes back whole in the same case (submit_outgoing_back with the post as its box had it, TASK-1024). The channel window's goes through send_channel_post_as, which hands the post to submit_outgoing, that is with nothing to give back.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A channel window's post whose banner picture can't upload comes back to that window's box, or to its channel's draft when the window is closed, with its subject, headline, banner, reply setting, text, pictures and quote
- [ ] #2 The status line says the post is back in its box, as for the main window's post
- [ ] #3 A test fails when the channel window's post goes without what to give back, with its red drill
<!-- AC:END -->
