---
id: TASK-0395
title: >-
  Channel meeting tabs: app picker contents and order, Rename and app tab
  Settings, as Teams
status: In Progress
assignee:
  - '@tcmV'
created_date: '2026-11-30T00:52:00Z'
updated_date: '2026-11-30T01:07:00Z'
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
- [ ] #1 The channel meeting's + app picker lists the same apps in the same order as Teams for ost-test1
- [ ] #2 Rename, an app tab's page and its Settings work as in Teams (checked live, tab removed after)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' picker code (811630 / 143369 / worker 37924) and its picker on "Design review" (winpc, CDP read + fiber props) for the app set, states and order.
2. Picker: merge recently used apps (Teams' unconsented MRU / contextless apps) when you may add apps there; meeting tab contexts as Teams maps them (chat, details); order = MRU sort then meeting-app hoist (pure fn + tests from Teams' captured data).
3. Harness --add-meeting-app with --rename-meeting-tab / --meeting-tab-settings / --remove-meeting-tab; drive the SharePoint config page over QtWebEngine CDP.
4. Live: OST (linuxlt, spatest = ost-test1) beside Teams on winpc; remove every tab added; confirm the post has no tab property left.
5. PR with task update.
<!-- SECTION:PLAN:END -->
