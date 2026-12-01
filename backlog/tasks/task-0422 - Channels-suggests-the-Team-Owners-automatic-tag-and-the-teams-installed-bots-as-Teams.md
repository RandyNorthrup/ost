---
id: TASK-0422
title: >-
  Channels: @ suggests the Team Owners automatic tag and the team's installed
  bots, as Teams
status: To Do
assignee: []
created_date: '2026-12-01T14:05:00Z'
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
- [ ] #1 Typing @ and a name in a channel's compose lists Teams' automatic Team Owners tag where Teams does, with its second line, checked side by side
- [ ] #2 A channel's @ lists the team's installed bots that match, with their descriptions, in Teams' order, and picking one inserts Teams' bot mention
<!-- AC:END -->
