---
id: TASK-0386
title: >-
  Personal accounts: profile editing, Report a concern, Synced contacts and
  presence gaps, as Teams
status: In Progress
assignee:
  - '@tperM'
created_date: '2026-11-29T18:44:00Z'
updated_date: '2026-11-29T19:21:00Z'
labels:
  - personal-accounts
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups left by PR #89 (TASK-0295/0296): not built or not matched.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Your profile: Edit name and Change profile picture work for a personal account as in Teams for personal use (checked live, restored after)
- [ ] #2 The profile card's Report a concern opens Teams' flow (opened and cancelled; nothing sent)
- [ ] #3 Settings > People > Synced contacts lists synced contacts and Remove works as in Teams (or matches Teams' empty state)
- [ ] #4 A work user's presence on a personal account's card reads as Teams shows it (Unknown), and the People list's Invite button for contacts not on Teams matches Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research on teams.live.com (own headless Chrome on linuxlt, Personal 1): Your profile ··· (Edit name, Change profile picture), card Report a concern (open, cancel), Settings > People > Synced contacts (Remove, Sync back), work user card, off-network rows (bundle).
2. Engine: personal_settings (picture PATCH/DELETE, contact sync PATCH, claim-code link), tfl_people (off-network contacts, report_user).
3. QML: PersonalPeopleView profile ··· + Edit name + ProfilePictureDialog; off-network Invite rows; ProfileCard Report a concern + work-user External/managed line/Status unknown; SettingsView Synced contacts page + ContactSyncQrDialog.
4. --tfl-profile-test harness; live check on linuxlt in own config dir as Personal 1; restore everything.
5. Docs (protocol §15), PR.
<!-- SECTION:PLAN:END -->
