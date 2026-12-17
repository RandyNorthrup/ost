---
id: TASK-0861
title: 'EmojiPanel: a category icon answered after its tab was gone throws a TypeError'
status: To Do
assignee: []
created_date: '2026-12-17T04:32:00Z'
labels:
  - bug
  - qml
dependencies: []
references:
  - desktop/qml/EmojiPanel.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Test-infra's overlap sweep of 2026-12-17 (results-1217, dark, light and High contrast) logged EmojiPanel.qml:391: TypeError: Value is null and could not be converted to an object, 11 times per theme (33 in all), each time the reaction picker opened. Each category tab (CategoryIcon) asks for its icon's SVG with an XMLHttpRequest and colours it in the answer's callback through its id. A tab can go before the answer comes: closing the picker drops the tabs (the panel makes nothing while closed), and so does the catalog coming in as the picker opens. The callback then reads a gone item. Fix: a tab drops its pending request when it goes, and the callback checks the tab is still there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A category tab that goes before its icon answers drops its request: no late callback, no TypeError or ReferenceError in the log
- [ ] #2 Left open, the picker still colours every category icon; opened again after early closes, the icons still come
- [ ] #3 A QML test (qmltestrunner, offscreen) opens the reaction picker and closes it at once, and fails on the code before the fix
<!-- AC:END -->
