---
id: TASK-0395
title: >-
  Channel meeting tabs: app picker contents and order, Rename and app tab
  Settings, as Teams
status: Done
assignee:
  - '@tcmV'
created_date: '2026-11-30T00:52:00Z'
updated_date: '2026-11-30T02:04:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from TASK-0392 (PR #103): the meeting's + app picker lacks Polly and Workflows, which Teams shows, and its recently used order differs; Rename, an app tab's page and its Settings weren't exercised live (the Codex-review fixes 9289b61b and cbd4d0a6 were only built).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The channel meeting's + app picker lists the same apps in the same order as Teams for ost-test1
- [x] #2 Rename, an app tab's page and its Settings work as in Teams (checked live, tab removed after)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' picker code (811630 / 143369 / worker 37924) and its picker on "Design review" (winpc, CDP read + fiber props) for the app set, states and order.
2. Picker: merge recently used apps (Teams' unconsented MRU / contextless apps) when you may add apps there; meeting tab contexts as Teams maps them (chat, details); order = MRU sort then meeting-app hoist (pure fn + tests from Teams' captured data).
3. Harness --add-meeting-app with --rename-meeting-tab / --meeting-tab-settings / --remove-meeting-tab; drive the SharePoint config page over QtWebEngine CDP.
4. Live: OST (linuxlt, spatest = ost-test1) beside Teams on winpc; remove every tab added; confirm the post has no tab property left.
5. PR with task update.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams research (winpc as ost-test1, Teams 26304; picker read via React props, bundles on linuxlt ~/teams-26304): the picker asks the team's apps with includeUnconsentedApps; the worker merges contextless apps (usage MRU apps not custom/personal-only, with the scope) - Polly and Workflows show as PreConsented. Only MeetingChat/MeetingDetails contexts count (side panel/stage don't). Order = usage MRU then meeting-app hoist (671688 Uu). Teams reads the MRU from its own IndexedDB usage store; winpc's lacked uses other clients recorded on 11-27, so its order lagged the middle tier's (after a SharePoint use Teams moved SharePoint before Website, as the MRU rule says).
- Teams' app tab (SharePoint Home, added and later removed in Teams): chevron menu Reload tab, Open in browser, Rename, Settings, About this tab, Move left, Move right, Remove; overflow submenu without Reload/Move. Rename dialog "Rename Home"; Settings = SharePoint's config page with only Save.
- Live run 1 (linuxlt, spatest = ost-test1): picker had Polly and Workflows; SharePoint added on the post (Home (1)), its page hosted, Rename to "OST TEST 395 renamed" saved, Settings re-picked News and the page re-framed at news.aspx, Remove cleared it. Extra apps vs Teams: Viva Learning (in the middle tier's MRU from 11-27, not in winpc Teams' stale store) and Files/"Shared" (now excluded).

- Live run 2 (new build): picker = Visio, Excel, PowerPoint, OneNote, Polly, Whiteboard, Word, Polls, Forms, SharePoint, Website (Link), Viva Learning, Power BI, Workflows, Planner, PDF, SharePoint Pages, Power Apps (Files/Shared gone). After restarting Teams on winpc (it had run since 11-27 with a stale usage cache; restarted with wv2on.ps1, debug value removed again), Teams' picker listed exactly the same 18 apps in the same order.
- Run 2: SharePoint tab added on the post (same property shape as Teams': id/order/definitionId/directive/name/type/settings{subtype,url,websiteUrl,entityId,dateAdded}), opened with the chevron, chevron menu Reload tab, Open in browser, Rename, Settings, About this tab, Remove; overflow menu Open in browser, Rename, Settings, About this tab, Remove (as Teams). Rename to "OST TEST 395 run 2", Settings to News (page re-framed at news.aspx), Remove. Teams' own Home tab removed in Teams; the post's properties afterwards: languageStamp, meeting, s2spartnername, no tab::.
- No calendar change was made (OST page stayed dirty:false, nothing sent).
- Move left/Move right (in Teams' open-tab chevron) not built here; a follow-up task covers them.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Channel meeting tabs as Teams: the "+" picker lists the same apps in the same order as Teams, and an app tab's page, Rename and Settings work as Teams.

Cause:
- Teams queries the team's apps with includeUnconsentedApps: its worker merges your recently used apps (usage MRU; not custom, not only personal, with the scope) into the list when you may add apps there. OST only took apps with a state in the channel/team lists, so Polly and Workflows were missing.
- OST counted a meeting side-panel tab as a meeting tab; Teams' filter maps only MeetingChat/MeetingDetails.
- Teams' order is the usage MRU then the meeting-app hoist; the earlier difference came from winpc Teams' stale usage cache (after a restart it matches OST exactly).

Fix:
- api::tab_add::tab_store: merge MRU apps (unconsented_mru_app, has_scope) where you may add apps (may_add_apps: team owner, or members/guests by the team's settings; chats always), after the conversation's own apps; Files stays out. picker_order (MRU sort + hoist) as a pure function.
- IcKind::TabChannelMeeting: chat/details contexts only.
- MeetingForm: the open added tab shows Teams' chevron with its menu (Reload tab first); the overflow submenu keeps Teams' shorter menu.
- Harness --add-meeting-app with --rename-meeting-tab, --meeting-tab-settings, --remove-meeting-tab.
- Spec docs/spec/add-a-tab.md updated.

Tests: tab_add unit tests (picker order from Teams' captured data, MRU merge rules, contexts); 16 passed in the agent build.

Live (linuxlt as ost-test1 beside Teams on winpc as ost-test1, "Design review"): picker identical to Teams after Teams' restart; SharePoint tab added, page hosted, renamed, Settings re-pointed to News, removed; Teams-added tab removed; the post has no tab property left.

Not built here: Move left / Move right on the open added tab (a follow-up task).
<!-- SECTION:FINAL_SUMMARY:END -->
