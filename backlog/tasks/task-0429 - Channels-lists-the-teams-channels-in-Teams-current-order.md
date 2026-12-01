---
id: TASK-0429
title: 'Channels: @ lists the team''s channels in Teams'' current order'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-01T20:44:00Z'
updated_date: '2026-12-01T21:55:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0422 (2026-12-01, Teams desktop 26304 on winpc, a pop-out of OST Test Team > OST test channel). Typing "@OST" Teams now lists the channels as OST test channel, OST test channel 2, OST threads test, OST layout test (also for "@t"). OST, following TASK-0416's reading of Teams (channels by id), lists OST threads test, OST test channel, OST layout test, OST test channel 2. Find which order Teams uses now (the team thread's topics order, or the conversation manager's copy of the thread with enableThreadFetchFromConversationMgrInMentions) and follow it.

Built so far: the team's channels in @ (TASK-0416, api::channels::mention_channels_from sorts them by id).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A channel's @ lists the team's channels in the order Teams lists them, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find where Teams' @ channel order comes from now (MentionsManagerTeamsChannels, ECS defaults, the thread copies) and check side by side.
2. Follow it in api::channels::mention_channels_from and ComposeBox's fallback.
3. Unit test; live side by side with the harness.
<!-- SECTION:PLAN:END -->
