---
id: TASK-0426
title: >-
  Channels: @ lists the bots Teams offers that aren't installed in the team,
  with Teams' add step
status: To Do
assignee: []
created_date: '2026-12-01T20:44:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0422 (2026-12-01, Teams desktop 26304 on winpc, OST Test Team > OST test channel). Teams' channel @ also lists team-scope bots from the team's entitlements that are NotInstalled or PreConsented, in the entitlements' order: "@s" lists SurveyMonkey, ScrumGenius, Site24x7 and Smartsheet, "@t" lists Talla after Forms (930187 Gt/Ht: a PreConsented app only when you may install apps). What Teams does when such a bot is picked and the post is sent (its add-app step, selectedAppInstallationState in 262200) needs research first; never add a third-party bot to the team just to look.

Built so far: installed bots (TASK-0422, store_content::mention_bots, ComposeBox.botRows).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A channel's @ lists the not-installed and pre-consented team bots Teams lists, in Teams' order, checked side by side
- [ ] #2 Picking one and posting does what Teams does (its add step), researched without adding a third-party bot
<!-- AC:END -->
