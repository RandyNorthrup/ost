---
id: TASK-0861
title: 'EmojiPanel: a category icon answered after its tab was gone throws a TypeError'
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-17T04:32:00Z'
updated_date: '2026-12-17T04:33:00Z'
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
- [x] #1 A category tab that goes before its icon answers drops its request: no late callback, no TypeError or ReferenceError in the log
- [x] #2 Left open, the picker still colours every category icon; opened again after early closes, the icons still come
- [x] #3 A QML test (qmltestrunner, offscreen) opens the reaction picker and closes it at once, and fails on the code before the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the sweep logs and EmojiPanel's CategoryIcon (the XHR callback at line 391).
2. Drop a tab's pending request when it goes (Component.onDestruction), and check the tab in the callback.
3. QML test: open the reaction picker and close it at once; control (icons come when left open); repeated open/close; the panel destroyed early.
4. Red on main, green on the fix; qmllint shows no new findings.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: CategoryIcon's XHR callback set ci.svg through its id; a tab gone before the answer (picker closed early, or the tabs rebuilt as the catalog comes in on open) left ci null. Every open builds the tabs twice (Recent + Custom first, then the full catalog), so released tabs with requests in flight happen on each open.
- Fix: the tab keeps its pending request (request), drops it (handler cleared, aborted) in Component.onDestruction and when its file changes; the callback also checks the tab is still there and is still its current request.
- Test: desktop/tests/tst_emoji_panel_close.qml (4 functions): icons come when left open; opened and closed at once, the gone tabs' requests are dropped (UNSENT, no handler) and no TypeError/ReferenceError is logged (failOnWarning); 5 quick open/close cycles then the icons still come; a panel destroyed before its icons came. Green 3/3 runs on the fix (Qt 6.11.2, offscreen); on main 3 of the 4 fail.
- Limit: under qmltestrunner the answers (data: URLs, local files, a refused 127.0.0.1:0 or an .invalid name) always arrive before the deferred deletion, so the TypeError itself doesn't show there; the test checks the dropped requests that prevent it.
- qmllint: EmojiPanel.qml 19 findings = its baseline (no new ones).
<!-- SECTION:NOTES:END -->
