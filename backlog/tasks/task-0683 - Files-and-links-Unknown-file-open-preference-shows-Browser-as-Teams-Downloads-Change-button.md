---
id: TASK-0683
title: >-
  Files and links: Unknown file-open preference shows Browser as Teams;
  Downloads Change button
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-11T23:57:00Z'
updated_date: '2026-12-12T05:20:00Z'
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
Teams (ost-test1, whose synced filesSettings.fileOpenPreference is 'Unknown', no Office installed) selects Browser under 'Always open Word, PowerPoint, and Excel files in:'; OST selects Teams. Teams' Downloads 'Change' is an outline button (96 x 32); OST's is a text button with a folder icon.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With an Unknown or missing synced preference the choice shown (and used) is the one Teams shows, from Teams' source
- [ ] #2 The Downloads Change control is Teams' button
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304 source (testpc1 CDP): Settings ▸ Files and links' current preference (settings-app GetUserFileOpenSettings, Flora), and the Downloads Change button.
2. Rust: an unset device choice follows the synced preference, Unknown/missing → Browser (files_logic::file_open_default, tested); QML shows the same.
3. The Change button as Teams' outline button.
4. Spec; qmllint; live check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26334 on testpc2 (ost-test2), 2026-12-12, CDP at 984 in Light: Files and links is the same (Browser chosen for an unknown preference; the Change button where OST now puts it).
<!-- SECTION:NOTES:END -->
