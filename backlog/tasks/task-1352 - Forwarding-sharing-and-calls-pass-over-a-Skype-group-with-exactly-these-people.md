---
id: TASK-1352
title: >-
  Forwarding, sharing and calls pass over a Skype group with exactly these
  people
status: In Progress
assignee:
  - '@lander2-agent'
created_date: '2026-12-28T02:41:00Z'
labels:
  - chat
  - calling
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
To send something to several people, OST looks for a group chat with exactly these people and makes a new one when there is none. It looks only at chats whose id ends in @thread.v2, so a group chat made in Skype (its id ends in @thread.skype, TASK-1317) is passed over and a second chat is made. That goes for forwarding a message, sharing an app or a file, calling several people from the Calls app, and adding a person to a one-to-one call. The same search takes a meeting's chat when exactly these people are in it; Teams takes only chats of the type Chat. Found while reading TASK-1317. Personal accounts only: in a work tenant only teams' old channels have such ids.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Forwarding, sharing an app or a file and calling several people use the existing group chat with exactly these people when it was made in Skype, and never a meeting's chat
- [ ] #2 Adding a person to a one-to-one call goes on in such a chat too when it has no name of its own
- [ ] #3 A test for each of the two places, red on the code before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One rule for both places: api::is_group_chat_id. 2. A test for each place, with a Skype group, an old channel and a meeting's chat. 3. Drills.
<!-- SECTION:PLAN:END -->
