---
id: TASK-1033
title: >-
  Harness check: a kept scheduled reply goes with its time, quote and delivery
  option
status: To Do
assignee: []
created_date: '2026-12-23T15:47:00Z'
labels:
  - compose
  - harness
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
0.6.4 made a posts channel's reply box take its post's kept draft with its quote, delivery option and schedule (TASK-1014, Codex on #901); its node test stops at the box's properties. As HarnessTimers.qml's schedule-kept-at-quit case does for a chat, check end to end in the offscreen harness: a reply's kept draft with a quote, Urgent and a time a week ahead, the post's reply box opened (ChannelPosts.openReply and PostThread.reopen), Send: setReplyQuote, setNextImportance and setNextSchedule get them, nothing is sent at once; and a time already passed is refused with the reply kept in its box. Needs a posts channel with one post the harness can load without an account (a fixture).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Offscreen harness case: a kept scheduled reply's Send passes its quote, Urgent and time to setReplyQuote, setNextImportance and setNextSchedule; nothing goes at once
- [ ] #2 The same with a time already passed: refused, the reply kept in its box
- [ ] #3 Both reply boxes covered (ChannelPosts' and PostThread's); a red drill
<!-- AC:END -->
