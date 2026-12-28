---
id: TASK-1352
title: >-
  Forwarding, sharing and calls pass over a Skype group with exactly these
  people
status: Done
assignee:
  - '@lander2-agent'
created_date: '2026-12-28T02:41:00Z'
updated_date: '2026-12-28T04:01:00Z'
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
- [x] #1 Forwarding, sharing an app or a file and calling several people use the existing group chat with exactly these people when it was made in Skype, and never a meeting's chat
- [x] #2 Adding a person to a one-to-one call goes on in such a chat too when it has no name of its own
- [x] #3 A test for each of the two places, red on the code before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One rule for both places: api::is_group_chat_id. 2. A test for each place, with a Skype group, an old channel and a meeting's chat. 3. Drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-28: group_chat_ids (forward, share an app or a file, call several people) and unnamed_group_chats (someone is added to a one-to-one call) both ask api::is_group_chat_id. The first one took a meeting's chat with exactly these people until now; Teams 26334 looks only at chats of the type Chat.
- On a cloud machine, whole suites: the desktop's 1635 tests three times and the engine's 5136 pass, both clippy runs are clean. The old rule back in either place turns that place's test red; an old channel taken for a group turns both red.
- Not live: no account of ours has a group chat made in Skype, so this is proven by the tests and by Teams' code. Whether the service lists such groups with these members the same way isn't known.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Forwarding, sharing an app or a file, calling several people and adding someone to a one-to-one call use the group chat with exactly these people when it was made in Skype, and no longer make a second one. A meeting's chat is no longer taken for one. Proven by tests, not live. How the window itself shows such a group is a task of its own.
<!-- SECTION:FINAL_SUMMARY:END -->
