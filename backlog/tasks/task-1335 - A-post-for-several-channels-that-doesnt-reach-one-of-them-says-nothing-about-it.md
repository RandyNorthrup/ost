---
id: TASK-1335
title: >-
  A post for several channels that doesn't reach one of them says nothing about
  it
status: To Do
assignee: []
created_date: '2026-12-27T17:53:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not run; 0.6.9 has it too. The service's answer to a post for several channels has a list of the channels it didn't reach (failedChannelIds, captured in Teams on 2026-12-24, empty there; TASK-1030's notes). OST reads only the post's id from the answer (new_cross_post, src/api/messages.rs), so the person believes that the post is in every channel.

What Teams shows then hasn't been seen: to read in its code, since it's hard to bring about.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams shows for a post that didn't reach every channel is in the notes, with where it was read
- [ ] #2 OST says which channels a post didn't reach, as Teams does
- [ ] #3 A test with an answer that names a failed channel is red without the fix
<!-- AC:END -->
