---
id: TASK-1266
title: Breakout rooms' settings and Followed threads show some words untranslated
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T03:43:00Z'
updated_date: '2026-12-27T16:20:00Z'
labels:
  - i18n
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In breakout rooms' settings the hours and minutes and the word "information", and in Followed threads the word "replies", stay in English in every language: they aren't passed through qsTr. Found reading TASK-0857's round c (2026-12-27).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 These words go through qsTr with the right plural forms, and the translation files carry them
- [ ] #2 A check finds no other plain English text in those two files
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
In work 2026-12-27, not on main yet: "or", "More information", the hours and minutes, and the number of replies go through qsTr with plural forms. tst_breakout_rooms_keys (13) and tst_quick_list_keys (11) are green on both Qt versions, test_l10n too. For #2 both files were searched for plain English text by hand; no automatic check does it.
<!-- SECTION:NOTES:END -->
