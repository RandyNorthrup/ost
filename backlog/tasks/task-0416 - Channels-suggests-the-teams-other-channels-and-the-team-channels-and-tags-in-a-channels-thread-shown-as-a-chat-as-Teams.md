---
id: TASK-0416
title: >-
  Channels: @ suggests the team's other channels, and the team, channels and
  tags in a channel's thread shown as a chat, as Teams
status: In Progress
assignee:
  - '@t416'
created_date: '2026-12-01T10:18:00Z'
updated_date: '2026-12-01T12:44:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0413 (2026-12-01, Teams desktop 26304 on winpc, OST Test Team). Typing "@OST" in a channel's compose, Teams lists after the people the team, then the current channel and the team's other channels that match (OST threads test, OST test channel, OST layout test, OST test channel 2), then tags (MentionsManager getChannelsAndTeams, maxChannelResultsFromAtMentions). OST offers only the current channel. In a threads channel's thread (the threads pane, Activity's thread chat, Followed threads) Teams lists the same team, channels and tags; OST's thread chats (Conversation with threadChannel) set no channelMention/teamMention/tagMentions, so they suggest people only. Built so far: the team, the current channel and the team's tags in the channel view, the post view and the channel window (ComposeBox channelMention/teamMention/tagMentions); the channel's people everywhere (TASK-0413, mentionChannel).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Typing @ and a name in a channel's compose lists the team's matching channels after the team, in Teams desktop's order (General, then the team's channels as the service lists them), checked side by side
- [ ] #2 A threads channel's thread shown as a chat (threads pane, Activity, Followed threads) suggests the team, channels and tags as Teams desktop does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (winpc CDP, bundles): MentionsManagerTeamsChannels.getChannelsAndTeams and reduceChannelsBySearchQuery.
2. Backend: api::channels::mention_channels (team thread: topics, spaceAdminSettings, General name; cached a minute), events request mentionChannels.
3. ComposeBox: teamsAndChannels(q) in Teams' order and match rule; Conversation sets channelMention/teamMention for a threads channel's thread shown as a chat.
4. Harness --undo-mention-test; live check against Teams on winpc; unit tests.
<!-- SECTION:PLAN:END -->
