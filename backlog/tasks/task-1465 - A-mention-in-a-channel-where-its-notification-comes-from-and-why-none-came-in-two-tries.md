---
id: TASK-1465
title: >-
  A mention in a channel: where its notification comes from, and why none came
  in two tries
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2027-01-01T03:31:00Z'
labels:
  - notifications
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In two tries with test accounts (2026-12-29 and 2026-12-31) one account wrote a post in a channel and mentioned a second one, whose OST had its own notes open. The second account's OST showed no notification within 40 seconds.

Its log shows three pushes from the chat service about 2 seconds after the post, and nothing in any of them counted as a new message from somebody else. So the code that makes the notification never ran. What the pushes held wasn't logged, and how that account had the channel set (shown or hidden, its notifications) wasn't read. The tries were for TASK-1314's look in the running app.

The cause isn't known. It can be the account's own settings, the service, or OST: OST makes this notification from the new message itself, while the service may tell of it only through the Activity feed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Read in Teams' code and written down: what Teams shows a channel mention's notification from (the message's own push, the Activity feed, or a read a push sets off), and which settings decide
- [ ] #2 Seen in Teams with test accounts and the channel's default settings: whether a mention in a channel brings a banner, with the channel shown and hidden
- [ ] #3 OST listens to the same source: a test with the pushes as the service sends them (ids made up) and nothing else brings the notification once, not twice; red first if OST is at fault
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The two tries' logs against OST's code: what three pushes without a new message can be. 2. Teams' code for the same pushes. 3. Teams itself with two test accounts. 4. The mock sends exactly those pushes; then the change, if one is needed.
<!-- SECTION:PLAN:END -->
