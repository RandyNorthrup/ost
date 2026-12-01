---
id: TASK-0429
title: 'Channels: @ lists the team''s channels in Teams'' current order'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T20:44:00Z'
updated_date: '2026-12-01T22:27:00Z'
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
- [x] #1 A channel's @ lists the team's channels in the order Teams lists them, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find where Teams' @ channel order comes from now (MentionsManagerTeamsChannels, ECS defaults, the thread copies) and check side by side.
2. Follow it in api::channels::mention_channels_from and ComposeBox's fallback.
3. Unit test; live side by side with the harness.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams desktop 26304 on winpc as ost-test1, and its 26304 bundles, 2026-12-01):
  - Side by side now: "@OST" in OST test channel lists OST threads test, OST test channel, OST layout test, OST test channel 2. That is by id. It's the same in the main window and in a pop-out of the channel (Open in new window).
  - MentionsManagerTeamsChannels.getThread reads the team thread from Teams' conversation manager when ECS People enableThreadFetchFromConversationMgrInMentions is on. config-prod's default is true, and this tenant's ECS doesn't override it. It takes `topics` in that copy's order, with no sort of its own.
  - Teams builds that copy's topics from the team list's channels (CSA) and writes them with orderBy(topics, ["id"], ["asc"]). Its IndexedDB copy of OST Test Team holds them by id.
  - A thread update replaces the copy's topics with the chat service's, unless ECS Sync enableExceededTopicsSync is on. The chat service lists them as they were made: OST test channel, OST test channel 2, OST threads test, OST layout test, both from /v1/threads/{team} and from the conversations list. So until the next team list sync, Teams briefly offers that order. TASK-0422's pop-out caught that window.
- Result: Teams' order is by id, which is what api::channels::mention_channels_from already does (TASK-0416). The code is unchanged. Its doc now records why, so the order isn't "fixed" to the service's again.
- An attempt that followed the service's order was reverted after the side-by-side check.
- Live (testpc1 WSL, this branch's harness build, OST Test 3, --word-mention-test): "@OST" lists OST Test Team, OST threads test, OST test channel, OST layout test, OST test channel 2, OST test tag, Share, after the people. This is the same order as Teams' "@OST", side by side. "@t" lists the channels in that order too, then OST test tag, Team Owners, Forms and Share.
- Unit test: mention_channels_follow_the_team_thread (by id), unchanged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A channel's @ already lists the team's channels in Teams' current order, which is by id. I checked it side by side today, and the reason is now documented.

**Research** (Teams desktop 26304 and its bundles):
- In Teams' main window and in a pop-out, "@OST" now lists OST threads test, OST test channel, OST layout test, OST test channel 2. That is by id.
- `MentionsManagerTeamsChannels` reads Teams' local copy of the team thread. ECS People `enableThreadFetchFromConversationMgrInMentions` is on by default.
- Teams builds that copy's `topics` from the team list's channels and writes them with `orderBy(topics, ["id"], ["asc"])`.
- A thread update swaps in the chat service's order (as the channels were made) until the next team list sync. That window is what TASK-0422 saw in a pop-out.

**Change:** none to the order. `api::channels::mention_channels_from` already sorts by id (TASK-0416); its doc now gives the reason. I tried following the service's order and reverted it after the side-by-side check.

**Checked:** live on testpc1 with OST Test 3 (`--word-mention-test`), "@OST" lists the same channels in the same order as Teams. The unit test `mention_channels_follow_the_team_thread` is unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
