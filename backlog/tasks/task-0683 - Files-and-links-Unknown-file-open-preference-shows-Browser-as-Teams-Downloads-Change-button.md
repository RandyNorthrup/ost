---
id: TASK-0683
title: >-
  Files and links: Unknown file-open preference shows Browser as Teams;
  Downloads Change button
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-11T23:57:00Z'
updated_date: '2026-12-28T09:41:00Z'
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

2026-12-28 (calendar agent): the parked branch is taken up again, on main of the day, together with TASK-0682. Its rule (Unknown is always Browser) was only half of Teams': read in the scripts of Teams web 26334.1703.5459.7547 (settings app, GetUserFileOpenSettings), the default is Browser while the file open experiment and its web default are on (ECS' files settings enableFileOpenExperimentInMultiWindow, or InBIM with showPreferenceDialog, and enableWebAsDefaultFileOpenPreferenceInMultiWindow; both on in Teams' own settings for work and school), or when Teams is turned off (disableTeamsFileOpenPreference); else Teams. A synced word Teams doesn't know, 'desktop' too, counts as Unknown. OST now does the same in one place for the page and for opening a file (files_logic::file_open_default, three tests; tst_settings_files_page.qml, 11). Before, opening a file didn't look at the synced choice at all. Not taken over: removeFileOpenInTeamsOption (off in Teams' settings) and Flora, the value Office on Windows shares with Teams. Open: #3 and the live side by side for #1 and #2 (slot on testpc2, 2026-12-30).

Until the synced settings have been read after a start, an Office file opened without a choice on this device opens in the browser too: with nothing read the synced choice counts as missing, and Teams' default applies (backend_files.rs open_default).

Built so far (#1237, on main since 2026-12-28): the choice for an Unknown or missing synced preference by Teams' own rule, and the Downloads Change button. Open: the side by side with Teams desktop (#3, and with it #1 and #2; slot on testpc2, 2026-12-30). The branch parked/task-0683-files-links named above is gone; its work is in #1237.
<!-- SECTION:NOTES:END -->
