---
id: TASK-0683
title: >-
  Files and links: Unknown file-open preference shows Browser as Teams;
  Downloads Change button
status: To Do
assignee: []
created_date: '2026-12-11T23:57:00Z'
updated_date: '2026-12-26T05:48:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-25 clean-up): branch parked/task-0683-files-links in ~/coding/ost (12-11, 83 lines): an Unknown or missing file-open preference shows and uses Browser, as Teams 26334 does (backend_files_logic.rs, with docs/spec/file-actions.md), and the Downloads Change control is a button placed 8 px right as measured; Teams 26334 read on testpc2 12-12 the same. Missing: a rebase on main (SettingsView.qml 42 commits since), tests for the preference rule, and the side-by-side record (#3). Start from the branch.

Task state (2026-12-26, calendar agent): no criterion is met on main. The work in the note above is only on the local branch parked/task-0683-files-links: not rebased, not in a PR, none of it on origin/main. So nothing is ticked and the status stays To Do until that branch is taken up again. What's missing is listed in the note above.

2026-12-26 (calendar agent): the branch is now on the fork as parked/task-0683-files-links at dbb8baedd324e9ceb6b4c96eed337a83a8d447b0, exactly as it was, not rebased. It stays parked: the work is real and what's missing is in the notes above. It is the first of the four to be taken up.
<!-- SECTION:NOTES:END -->
