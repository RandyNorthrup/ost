---
id: TASK-1168
title: 'Settings: a page picked in the left pane opens at its top, as Teams'
status: To Do
assignee: []
created_date: '2026-12-25T20:04:00Z'
updated_date: '2026-12-25T20:08:00Z'
labels:
  - settings
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams opens a Settings page at its top whichever page you came from (seen live 2026-12-12 during TASK-0681). OST resets the page's scroll only when a link opens Settings at a setting and in pageForTest; a page picked in the left pane opens at the scroll position the previous page had.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A page picked in Settings' left pane (pointer or keys) opens scrolled to its top, whatever the previous page's scroll was, as Teams 26334
- [ ] #2 A QML test scrolls one page down, picks another and reads its scroll at 0; red without the fix
- [ ] #3 Checked side by side with Teams desktop 26334
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: the fix was written on 2026-12-12 as b8982d925 on branch parked/task-0681-nav-keys (deleted after this note), in SettingsView.qml onPageChanged, after `subPage = ""`:
```
        // (Teams opens a page at its top, whichever page you came from:
        // live 2026-12-12, TASK-0681.)
        content.contentY = 0
```
No test then. On main (5a02ebc4d) only the deep-link open and pageForTest set content.contentY = 0.
<!-- SECTION:NOTES:END -->
