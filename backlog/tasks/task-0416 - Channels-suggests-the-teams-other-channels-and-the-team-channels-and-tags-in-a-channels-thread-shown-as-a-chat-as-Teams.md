---
id: TASK-0416
title: >-
  Channels: @ suggests the team's other channels, and the team, channels and
  tags in a channel's thread shown as a chat, as Teams
status: In Progress
assignee:
  - '@t416'
created_date: '2026-12-01T10:18:00Z'
updated_date: '2026-12-01T13:12:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams desktop 26304 on winpc, CDP and the 26304 bundles): MentionsManager.getMentions asks MentionsManagerTeamsChannels.getChannelsAndTeams with the query (not for a bare "@"). For a standard channel it reads the team's thread (General's; a private or shared channel's own) and lists: the team (if spaceAdminSettings.userSettings.teamMention, or you're an Admin of the thread; standard channels only), then if channelMention: General (topicThreadTopic, else "General"), then the thread's `topics` (the team's other channels, not deleted, in the service's order: by id). The current channel also answers to "channel", the team to "team". reduceChannelsBySearchQuery keeps those whose name (or alias) matches `(?:^|\P{L})(query)` case-insensitively, at most 20 (maxChannelResultsFromAtMentions).
- Side by side in Teams (pop-outs of OST test channel, and a thread of OST threads test): "@OST" -> OST Test 2, OST Test 3, OST Test Team (Team), OST threads test, OST test channel, OST layout test, OST test channel 2 (Channel), OST test tag (1 person), Share. "@chan" -> OST test channel, OST test channel 2 (in the thread: OST threads test first). "@gen" -> General. "@team" -> OST Test Team, Team Owners (Automatic group), Forms (bot). "@2" -> OST Test 2, OST test channel 2. The current channel is not moved first: the order is the topics order (the AC's "current first" corrected).
- Fix: api::channels::mention_channels(_from) + events request mentionChannels (team thread kept a minute, as Teams); ComposeBox.teamsAndChannels (Teams' order, aliases, match rule, 20; team-list fallback sorted by id until the thread answers); Conversation sets channelMention/teamMention for a threads channel's thread shown as a chat (and the channel), from the team holding the channel.
<!-- SECTION:NOTES:END -->
