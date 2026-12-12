---
id: TASK-0680
title: >-
  Settings text and values as Teams 26304: App language value, language note,
  DND note, Editor spellcheck card
status: To Do
assignee: []
created_date: '2026-12-11T23:57:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams 26304: the disabled App language dropdown shows the current language ('English (United States)') while Follow OS settings is on; the Language card's note is 'Restart Teams to apply language settings'; Privacy's DND sub-setting note is 'Turning this setting off will change your status to busy and let you receive calls and notifications.'; Editor spellcheck shows its text and Manage only.
OST: an empty App language box (search icon only), 'Please restart OST to apply language settings. Date time and time format settings are applied automatically.', '... receive calls, as well as urgent and priority contact notifications.', and the Editor card lists the language, Correct words while typing, Spelling and four checkboxes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 App language shows the current language while disabled, as Teams
- [ ] #2 The notes match Teams 26304's strings (with Teams' name where OST shows its own)
- [ ] #3 The Editor spellcheck card shows what Teams 26304 shows (its rows only when Teams shows them)
- [ ] #4 Checked side by side with Teams desktop
<!-- AC:END -->
