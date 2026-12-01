---
id: TASK-0422
title: >-
  Channels: @ suggests the Team Owners automatic tag and the team's installed
  bots, as Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T14:05:00Z'
updated_date: '2026-12-01T21:07:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0416 (2026-12-01, Teams desktop 26304 on winpc, OST Test Team > OST test channel and a thread of OST threads test). Typing "@team" in a channel's compose, Teams lists OST Test Team (Team), then "Team Owners" with "Automatic group" (an automatic tag, peopleTargeting enableOwnersTag / enableAutomaticTags) and "Forms for Microsoft Teams" with its description (an installed bot). OST lists only the team. Built so far: the team, General, the team's channels and its tags (TASK-0416, ComposeBox.teamsAndChannels and tagMentions); a bot's mention when a suggested action gives it (mention-bot).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Typing @ and a name in a channel's compose lists Teams' automatic Team Owners tag where Teams does, with its second line, checked side by side
- [x] #2 A channel's @ lists the team's installed bots that match, with their descriptions, in Teams' order, and picking one inserts Teams' bot mention
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (bundles on linuxlt, winpc Teams pop-out of OST test channel via CDP): MentionsManagerTags.getTeamTags/filterTags (Owners tag), getChannelMentionResults/Gt (bots), row media and insertion HTML.
2. Rust: store_content::mention_bots(_from_aggregated): the team's installed bots Teams offers (bot with Team scope, not notification-only, not the outgoing webhook app, installed states) in entitlement order with bot id, app id, name, short description, icon; kept a minute. channels::mention_channels_from: hasOwningTeamAccess from channelCapabilities. Events request mentionBots (icons as local files).
3. ComposeBox: Team Owners tag added to the tags as Teams (ECS enableOwnersTag, private channels only with enableOwnersTagInPrivateChannel, not without owning-team access), Teams' tag filter (word-start match, members > 0, by name, 10); bots after tags for a query, picking inserts per-word mention-bot with the app id; Owners row (braces icon, Automatic group), bot row (app icon, description wrapping), picker width grows to 500 as Teams.
4. Harness --owners-bots-mention-test; unit tests; live side by side with Teams on winpc; PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams desktop 26304: bundles on linuxlt ~/teams-26304, and a pop-out of OST Test Team > OST test channel on winpc driven over CDP, as ost-test1):
  - Tags: MentionsManagerTags.getTeamTags adds Teams' automatic Team Owners tag (tagId "owners", "Team Owners", memberCount 1, tagType team) to the team's tags when ECS peopleTargeting enableOwnersTag (default on), in a private channel only with enableOwnersTagInPrivateChannel (default off), and not when a shared channel's channelCapabilities say hasOwningTeamAccess false. filterTags keeps a tag whose name matches `(?:^|\P{L})(query)` and that has members, ordered by name, at most 10. Its row: the braces icon on a 32 px #F0F0F0 circle (#616161), second line "Automatic group".
  - Bots: getChannelMentionResults lists, after the people, team, channels and tags and before Share, the team's installed apps (Gt, install scope Team) whose first bot has the Team scope and isn't notification-only, less the outgoing webhook app, in the entitlements' order, for a typed query matched like a tag. Row: the app picture in Teams' squircle, the name, its short description (wrapping; the list grows to 500 wide).
  - Picking: Forms goes in as one `<mention type="bot" mri="28:0af95b67-…" appid="81fef3a6-…">` per word (Forms, for, Microsoft, Teams); Team Owners as `<mention type="tag" mri="owners">` per word.
- Teams side by side (2026-12-01): "@team" OST Test Team (Team), Team Owners (Automatic group), Forms for Microsoft Teams (Easily create surveys, quizzes and polls.), Share. "@own" Team Owners. "@forms" and "@micro" Forms. "@tag" OST test tag. "@polls" nothing (Polls is notification-only).
- Fix: store_content::mention_bots(_from_aggregated) (aggregatedEntitlements, catalog icons for built-in apps, kept a minute); events request mentionBots (icons as local files); channels::mention_channels_from returns owningTeamAccess; ComposeBox.tagRows (Owners tag, Teams' tag filter), teamBots/askTeamBots/botRows, Owners and bot rows (braces-20 icon, AppIcon), the second line wraps for bots, the picker as wide as its longest row (300 to 500), boldMatch uses Teams' word-start rule.
- Live (testpc1 WSL, this branch's harness build, OST Test 3, --owners-bots-mention-test): "@team" OST Test Team, Team Owners / Automatic group, Forms for Microsoft Teams / Easily create surveys, quizzes and polls., Share; "@own" Team Owners; "@forms" and "@micro" Forms; "@tag" OST test tag; "@polls" nothing. Same as Teams, with the same icons. Picking Forms puts mention-bot:28:0af95b67-5890-4306-9c1c-a8591cead09e|81fef3a6-72aa-4648-a763-de824aeafb7d on each of its four words (Teams' ids); picking Team Owners puts mention-tag:owners. Nothing was posted.
  - First run showed initials for Forms: the team's definitions give built-in apps relative icons; the catalog's picture is used now, as Manage apps does.
- Unit tests: mention_bots_are_the_teams_installed_team_bots_in_entitlement_order, mention_channels_follow_the_team_thread (owningTeamAccess), run on testpc1.
- Differences left for follow-up tasks (not this task's criteria): Teams also lists team bots that aren't installed (NotInstalled or PreConsented: "@s" SurveyMonkey, ScrumGenius, Site24x7, Smartsheet; "@t" Talla); Teams opens a picked bot's command menu; Teams inserts team, channel and tag mentions one per word; Teams now lists the team's channels in a different order from TASK-0416's (by id).
- Not verified live: a bot whose description wraps (the team's only installed bot has a one-line one), private and shared channels (none in the tenant), more than one matching installed bot (only Forms is installed with a team bot).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A channel's @ now lists Teams' automatic Team Owners tag and the team's installed bots, as Teams desktop 26304 does.

**Research** (Teams' 26304 bundles, and a pop-out of OST Test Team > OST test channel on winpc):
- MentionsManagerTags adds the Team Owners tag ("owners", second line "Automatic group") to the team's tags. It follows ECS enableOwnersTag, and in a private channel enableOwnersTagInPrivateChannel. A shared channel without access to its owning team doesn't get it. Tags are matched where a word starts, need members, are ordered by name, and at most 10 are kept.
- getChannelMentionResults puts the team's installed bots after the tags, in the entitlements' order. A bot needs the Team scope and must not be notification-only; the outgoing webhook app is left out. Each shows its picture and short description. Picking one inserts one bot mention per word, with the bot's 28: id and the app id.

**Changes**
- `store_content::mention_bots(_from_aggregated)`: the team's offered bots, from aggregatedEntitlements, with catalog icons for built-in apps, kept a minute. Events request `mentionBots`, with icons saved as local files.
- `channels::mention_channels_from` also returns `owningTeamAccess`.
- `ComposeBox`: `tagRows` (Owners tag and Teams' tag filter), `botRows`. Owners and bot rows have the braces-20 icon and the app picture in Teams' squircle. Bot descriptions wrap, and the picker grows from 300 to 500 wide. Bold matches use Teams' word-start rule.
- Harness `--owners-bots-mention-test`.

**Checked**: side by side with Teams for `@team`, `@own`, `@forms`, `@micro`, `@tag` and `@polls` (OST Test 3 on testpc1, ost-test1 in Teams on winpc). Picking Forms gives Teams' ids on each word. Unit tests pass.

**Follow-ups**: bots Teams offers that aren't installed, a bot's command menu, per-word team/channel/tag mentions, and the channel order Teams uses now.
<!-- SECTION:FINAL_SUMMARY:END -->
