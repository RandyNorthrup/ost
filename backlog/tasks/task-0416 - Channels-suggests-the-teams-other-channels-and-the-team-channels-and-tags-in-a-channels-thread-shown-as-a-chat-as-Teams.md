---
id: TASK-0416
title: >-
  Channels: @ suggests the team's other channels, and the team, channels and
  tags in a channel's thread shown as a chat, as Teams
status: Done
assignee:
  - '@t416'
created_date: '2026-12-01T10:18:00Z'
updated_date: '2026-12-01T16:21:00Z'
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
- [x] #1 Typing @ and a name in a channel's compose lists the team's matching channels after the team, in Teams desktop's order (General, then the team's channels as the service lists them), checked side by side
- [x] #2 A threads channel's thread shown as a chat (threads pane, Activity, Followed threads) suggests the team, channels and tags as Teams desktop does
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
- Research (Teams desktop 26304 on winpc, CDP and the 26304 bundles): MentionsManager.getMentions asks MentionsManagerTeamsChannels.getChannelsAndTeams with the query (not for a bare "@"). For a standard channel it reads the team's thread (General's; a private or shared channel's own) and lists: the team (if spaceAdminSettings.userSettings.teamMention, or you're an Admin of the thread; standard channels only), then if channelMention: General (topicThreadTopic, else "General"), then the thread's `topics` (the team's other channels, not deleted, by id). The current channel also answers to "channel", the team to "team". reduceChannelsBySearchQuery keeps those whose name (or alias) matches `(?:^|\P{L})(query)` case-insensitively, at most 20 (maxChannelResultsFromAtMentions).
- Side by side in Teams (pop-outs of OST test channel, and a thread of OST threads test): "@OST" -> OST Test 2, OST Test 3, OST Test Team (Team), OST threads test, OST test channel, OST layout test, OST test channel 2 (Channel), OST test tag (1 person), Share. "@chan" -> OST test channel, OST test channel 2 (in the thread: OST threads test first). "@gen" -> General. "@team" -> OST Test Team, Team Owners (Automatic group), Forms (bot). "@2" -> OST Test 2, OST test channel 2. The current channel is not moved first: the order is the topics order (the AC's "current first" corrected).
- Fix: api::channels::mention_channels(_from) + events request mentionChannels (team thread kept a minute, as Teams); ComposeBox.teamsAndChannels (Teams' order, aliases, match rule, 20; team-list fallback sorted by id until the thread answers); Conversation sets channelMention/teamMention for a threads channel's thread shown as a chat (and the channel), from the team holding the channel.

- Live (testpc1 WSL, this branch's harness build, OST Test 3, --undo-mention-test; Teams desktop 26304 on winpc as ost-test1 in pop-outs of OST test channel and of a thread of OST threads test):
  - "@OST" in OST test channel's compose: OST Test Team, OST threads test, OST test channel, OST layout test, OST test channel 2, OST test tag, Share, after the people (OST Test 1 and 2 for OST Test 3; Teams as ost-test1: OST Test 2 and 3). Same order as Teams. "@test" is the same. "@chan" gives OST test channel and OST test channel 2. "@gen" gives General. "@2" gives OST Test 2 and OST test channel 2. All as Teams.
  - The same thread shown as a chat (Followed threads): "@OST" lists the same as in Teams' thread. "@chan" gives OST threads test, OST test channel, OST test channel 2. "@" gives the people, Add agent to the channel and Share. All as Teams.
  - The first run listed the channels in the chat service's order (as made); Teams' is by id. Fixed and checked again.
  - The picker now scrolls inside its 310 height, as Teams' list does. Before, the extra rows spilled out under it.
- Not in OST yet: Teams' "@team" also lists "Team Owners" (Automatic group) and the Forms bot. That is TASK-0422.
- Unit tests: mention_channels_follow_the_team_thread, run on testpc1.
- Not verified: private and shared channels (the tenant has none), and a member of a team whose settings forbid team or channel mentions (OST Test Team allows both). Both follow Teams' code.

- Rebased on TASK-0417 (#135): the posts list's Reply in thread box is a full ComposeBox with the channel, team and tags set, so it gets the same rows. Rechecked live on testpc1 (OST Test 3): "@OST" in a post's reply box lists OST Test Team, OST threads test, OST test channel, OST layout test, OST test channel 2, OST test tag; "@chan" OST test channel, OST test channel 2; "@gen" General, as in the channel's compose and in Teams. Full suites pass on testpc1 (1316 + 94).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
**Research** (Teams desktop 26304 on winpc: its 26304 bundles, its IndexedDB copy of OST Test Team's thread, and side by side in pop-outs). After the people, `MentionsManagerTeamsChannels.getChannelsAndTeams` lists, from the team's thread (a private or shared channel's own):
- the team, for a standard channel, when the team's `spaceAdminSettings.userSettings.teamMention` allows it (an owner always may);
- when `channelMention` allows it: General, then the team's other channels (`topics`, not deleted). Teams offers them by id. The chat service lists them as they were made, which is a different order.
- The current channel also answers to "channel", and the team to "team". A row is kept when its name or alias matches `(?:^|\P{L})(query)` case-insensitively. At most 20 are kept.
- Then tags.

In Teams, "@OST" in OST test channel lists OST Test Team, OST threads test, OST test channel, OST layout test, OST test channel 2, then OST test tag. A thread of OST threads test lists the same. The current channel isn't moved first; the AC was corrected to match.

**Cause.** OST offered only the team and the current channel, matched by a word's start. A threads channel's thread shown as a chat set no team or channel, so it suggested people only.

**Fix.**
- `api::channels::mention_channels(_from)` and the events request `mentionChannels`:
  - read the team's thread and keep it a minute, as Teams does;
  - return the team and channel permissions, General's name, and the channels by id.
- `ComposeBox.teamsAndChannels`: Teams' order, aliases, match rule and limit. Until the thread answers, it uses the team list's standard channels by id.
- `Conversation`: sets the channel and team (so tags work too) for a threads channel's thread shown as a chat, from the team that holds the channel.
<!-- SECTION:FINAL_SUMMARY:END -->
