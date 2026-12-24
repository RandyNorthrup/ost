---
id: TASK-1033
title: >-
  Harness check: a kept scheduled reply goes with its time, quote and delivery
  option
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-23T15:47:00Z'
updated_date: '2026-12-24T21:27:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A QML unit test (offscreen, the backends' mocks), not a harness mode: HarnessTimers.qml stays as it is; the mock ChatBackend records the calls, gives the kept draft (draftJson) and refuses a passed time (sendRefusal), as the backend does.
2. Both reply boxes: ChannelPosts.openReply and PostThread.reopen take the kept draft; Send (submit) then gives the reply its quote (sendThreadReply's quote: main has no setReplyQuote), Urgent and time before it; a passed time is refused and the box keeps it all.
3. Hold on main and on 0.6.5 (its sendAsReply adds refusals for files only).
4. Red drill: sendAsReply without the time (the reply would go at once).
<!-- SECTION:PLAN:END -->
