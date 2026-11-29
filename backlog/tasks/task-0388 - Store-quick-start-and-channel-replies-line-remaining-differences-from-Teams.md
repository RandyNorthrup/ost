---
id: TASK-0388
title: 'Store quick start and channel replies line: remaining differences from Teams'
status: Done
assignee:
  - '@tstO'
created_date: '2026-11-29T18:44:00Z'
updated_date: '2026-11-29T20:58:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups left by PR #90 and #92: Teams mixes suggestions from its local chat store into quick-start search (e.g. 'Just me' adds 'Customer feedback'); the Preferred badge and an app's preferred section order aren't built; on one older channel post Teams names 'from you' while OST names 'from you and OST Test 2'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Quick-start search adds the same local suggestions Teams does for the same account
- [x] #2 Apps with a preferred section order or Preferred badge show them as Teams does (checked with an app that has one)
- [x] #3 The replies line names the same people as Teams on every post in OST Test Team > General
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams (web build in my headless Chrome as ost-test1, logpoints in the worker; 26304 bundles on linuxlt) for the quick-start search, the preferred place and the replies line.
2. Quick start: defaultInstallScope -> preferred place first + Recommended badge; Teams' search tokens/counts; meeting chats follow the chat rule.
3. Replies line: compare every General post in OST and Teams with the CSA reply summaries.
4. Harness: --quick-start-queries, --replies-lines; live side-by-side checks; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (Teams web as ost-test1 in my headless Chrome on linuxlt, logpoints on the worker's suggestion result and its Substrate replies; the 26304 bundles; winpc desktop read over CDP):
- The quick start's powerbar request takes the resolver's standard route, so processedLocalGoToSuggestions (go-to only) never applies; local results stand in only when Substrate is slower than localSearchDelayInMs (1000 ms); it answered in 0.3-0.4 s. "Just me" -> "Customer feedback" is the picker's own match ("me" in "customer"), which OST already had.
- Real differences found and fixed: powerbar chats you hid (OST 0.2.0 release, OST TEST group call) are added by Teams; the powerbar step was skipped when the app's places were still loading; Teams' words (split on spaces, deburr) and counts (a channel adds its team's); meeting chats follow the chat rule.
- Preferred place: defaultInstallScope -> wt sort and the "Recommended" badge (measured: 80x20, 10 right of the heading, radius 4, #C5CBFA border on #E8EBFA, 10 px semibold #4F52B2). Polly (Team) checked live; Linkando Playbooks (Meetings) added personally in Teams web for the check and removed right after (Manage your apps, through OST's harness).
- Teams' place rules (512365 aG/Qy) ported: Linkando offers meetings then chats, no channels, in both.
- Replies line: CSA rcLiteSummary for every General post agrees with Teams web and OST (8 x "Open 5 replies from OST Test 3", 1 x "Open 4 replies from you and OST Test 2"). winpc desktop still says "from you": its stored copy of that chain has no summary and missed OST Test 2's reply. OST now also drops senders whose replies were all deleted, as the summary does.
- Left: the meetings list itself (calendar window) differs -> TASK-0391.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Quick start search, preferred place and the channel replies line checked against Teams web as ost-test1, with the remaining differences fixed.

- Preferred place: the definition's defaultInstallScope puts that place first (section and pill) with Teams' "Recommended" badge beside its heading (also while searching; not on "Can't add" sections or View more).
- Places: Teams' channel/chat rules (512365 aG/Qy, enableStaticTabsInStore), e.g. Linkando Playbooks offers meetings then chats.
- Search: Teams' words and counts (deburr, single-space split, channel + team counts), 200 ms box delay, powerbar chats you hid are added as Teams does, the powerbar step waits for the app's places instead of being skipped, meeting chats follow the chat rule.
- Local suggestions: Teams adds none in normal use (standard route; IndexedDB results only replace Substrate after 1 s); 14 searches gave the same chats in both.
- Replies line: matches the CSA reply summaries and Teams web on every General post; senders whose replies were all deleted drop out.
- Harness: --quick-start-queries, quick start by app id, --replies-lines. Unit tests for the preferred place and Linkando's places.
- Follow-up: TASK-0391 (the meetings list).
<!-- SECTION:FINAL_SUMMARY:END -->
