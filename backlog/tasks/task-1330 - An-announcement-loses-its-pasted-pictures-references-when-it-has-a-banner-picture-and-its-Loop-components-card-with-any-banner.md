---
id: TASK-1330
title: >-
  An announcement loses its pasted pictures' references when it has a banner
  picture, and its Loop component's card with any banner
status: In Progress
assignee:
  - '@close-out-agent'
created_date: '2026-12-27T17:49:00Z'
updated_date: '2026-12-28T02:18:00Z'
labels:
  - desktop
  - channels
  - compose
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not run; 0.6.9 has it too (post_body, src/api/outbox.rs).

- A banner picture's media store id takes the place of the whole amsreferences list, so the pictures pasted into the post's text are no longer in it. Teams lists every picture a message uses there; what a recipient sees without them wasn't tested.
- A banner's card takes the place of the whole cards list, so a Loop component in the same post loses its card, while its place in the text stays.

First to find out: whether Teams' own composer lets a person put a Loop component into an announcement, and what it sends then.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An announcement with a banner picture and pasted pictures lists all of them in its amsreferences, as Teams does
- [ ] #2 An announcement with a Loop component goes as Teams sends it, or the box says before sending that the two don't go together, as Teams does (seen in Teams first)
- [ ] #3 Tests for both, each red without the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The banner picture's reference joins the others in post_body, each once.
2. Look in Teams whether a Loop component goes into an announcement, and what is sent; then the same, or a word before sending.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1219): 2026-12-28, #1: post_body adds the banner picture's id after the pasted pictures' and the files' previews', each once. Test: a_banners_picture_joins_the_posts_others (no pasted picture, two, and two with a file; each posted and scheduled). 0.6.11 replaces the list too (read in its code, not run). What a recipient saw without the references wasn't tested.
#2 is open, and with it its half of #3.
<!-- SECTION:NOTES:END -->
