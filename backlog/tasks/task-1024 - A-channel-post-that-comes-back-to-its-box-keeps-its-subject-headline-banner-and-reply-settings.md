---
id: TASK-1024
title: >-
  A channel post that comes back to its box keeps its subject, headline, banner
  and reply settings
status: To Do
assignee: []
created_date: '2026-12-23T09:40:00Z'
updated_date: '2026-12-23T14:00:00Z'
labels:
  - compose
  - reliability
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A channel post (or announcement) that comes back to its box loses everything the post composer adds to the text: the subject, the announcement's headline and banner picture, and who can reply. It happens when Teams refuses a scheduled post (its time passed while its pictures uploaded, or the service says no), when a post's picture can't upload, and when a post is kept as a draft and opened again. The text, quote, Urgent and schedule come back; the post composer doesn't open again. In 0.6.2 a refused scheduled post was lost whole, so 0.6.3 is a partial improvement, and 0.6.3 lists the gap as a known limitation. Both return paths build the returned draft without the post fields: rich_back (the picture path) and the plain-text scheduled path in send_composed (back_draft).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A refused scheduled channel post comes back with the post composer open and its subject, headline, banner picture and reply setting as sent
- [ ] #2 A channel post whose picture can't upload comes back the same way
- [ ] #3 A channel post's draft, left and opened again, has its subject, headline, banner picture and reply setting
- [ ] #4 Tests cover each field (subject, announcement headline, banner picture, reply permissions) on each return path, each with a red drill
- [ ] #5 A channel post whose banner picture can't upload comes back to its own channel's box or draft with its subject, headline, banner picture, reply setting, text, pictures and schedule, and nothing of it is posted
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
0.6.4 (review): a post with only its subject, headline, banner, reply setting or other channels and no text was lost when you left the channel (an empty box keeps no draft, and the composer was reset); kept now as a draft of its own on this device, not in Drafts and not roamed (what Teams does with one isn't measured); an untouched composer makes none, and one cleared or closed leaves none. Kept with files attached too. A post with files went without its fields unannounced (files and a clip's message can't carry them, since 0.6.0); Send now says so and sends nothing, the box keeping it all.
<!-- SECTION:NOTES:END -->
