---
id: TASK-1295
title: >-
  Sharing control bar: in another app language it isn't found by its English
  title, so on Wayland it is an ordinary window
status: To Do
assignee: []
created_date: '2026-12-27T07:21:00Z'
labels:
  - wayland
  - sharing
  - i18n
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
native.cpp finds the bar by its window title (window_titled) and backend.rs passes the fixed text "Sharing control bar", while the QML's title is translated (calling:k6alsz5td in desktop/i18n/ids.json). In a language where Teams has a text for it, preparing the bar fails: no layer surface, so it isn't kept at the top and has no keyboard rule. Found by reading the code (TASK-1148), not seen. The notifications' window title has no id, stays English and is found.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The bar is found whatever its title says: its window is handed over, not looked up by a text
- [ ] #2 A check with the bar's title in another language (red drill)
<!-- AC:END -->
