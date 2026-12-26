---
id: TASK-0390
title: 'Personal accounts: recording for Microsoft 365 subscribers, as Teams'
status: To Do
assignee: []
created_date: '2026-11-29T20:09:00Z'
updated_date: '2026-12-25T19:37:00Z'
labels:
  - personal-accounts
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From TASK-0302 (PR #94): Record on a personal account's call bar always opens Settings > Plans and upgrades with the Microsoft 365 offer, even for an account that has Microsoft 365, so OST can't record personal meetings at all. Needs a personal test account with a Microsoft 365 subscription to see what Teams does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With a Microsoft 365 personal account, Record behaves as in Teams for personal use (captured and checked live)
- [ ] #2 Without a subscription, Record still opens the plans offer
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-05 (@limits0550): Known limit, blocked outside our control: needs a personal test account with a Microsoft 365 subscription; none exists and none is to be bought. Documented in CHANGELOG [Unreleased] Known limits and docs/help/get-started/personal-accounts.md (Limits).

Backlog collection 2026-12-25 (status checked against origin/main 5a02ebc4d): priority set: low (needs a Microsoft 365 subscriber's personal account; licence or cost for Randy).
<!-- SECTION:NOTES:END -->
