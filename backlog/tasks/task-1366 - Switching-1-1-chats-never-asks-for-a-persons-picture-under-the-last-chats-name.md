---
id: TASK-1366
title: >-
  Switching 1:1 chats never asks for a person's picture under the last chat's
  name
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-28T00:50:00Z'
updated_date: '2026-12-28T01:36:00Z'
labels:
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code of main on 2026-12-28; not measured.

Opening another chat sets the chat's id first and its name a moment later. The header's picture asks as soon as either changes, so it asks for the next person's picture under the last person's name, then again under their own: one request too many at every switch between two 1:1 chats, once for each such pair of names.

For someone without a photo the service draws the picture from the name it is asked with, so that first request brings the next person's circle with the last person's initials. It is kept in the picture cache as one of theirs. It can show:

- In an avatar that has no name for the person yet (a profile card opening, a list before its names are there): it takes the person's newest kept picture, whatever name it was asked with. The wrong initials stay until the name is known, and an avatar that never gets a name keeps them until OST is closed.
- In the header, when the picture under the right name can't be fetched: the wrong one stays instead of the initials OST draws itself.

While both requests work, the header itself shows the right one: the id and the name change within one step, before anything is drawn.

A group chat's picture is the same whatever its name (TASK-0935 has that part): this task is about people.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Switching from one 1:1 chat to another asks for the next person's picture once, under their own name; the header's picture is as quick as before (a kept picture on the first frame)
- [ ] #2 No picture is asked for or kept under another person's name, in the header or in any other avatar whose person and name change one after the other
- [ ] #3 Wrong initials that are in the cache already don't come back from it: not in an avatar without a name, and not when the right picture can't be fetched
- [ ] #4 A person's own picture still shows at once in an avatar without a name yet (TASK-0853)
- [ ] #5 Tests: the requests of a switch between two chats, and a kept picture with another person's initials; red without the change
<!-- AC:END -->
