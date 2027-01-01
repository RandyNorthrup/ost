---
id: TASK-1370
title: 'Harness: what the js command makes stops working at once'
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T01:29:00Z'
updated_date: '2026-12-28T01:29:00Z'
labels:
  - desktop
  - bug
  - qml
  - tests
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The test harness's `js` command (HarnessTimers.qml, rc_eval.mjs) makes a throwaway object, runs the expression in it and destroys the object right after. What the expression itself makes with Qt.createQmlObject or Qt.createComponent belongs to that object's context, and the context ends with the object. The new page or window stays on the screen, but its functions are gone ("Property 'x' is not a function") and its bindings no longer follow anything.

Looks and live checks use this to show a page without an account, so they show a page that is half dead. Found on 2026-12-28: People's row menu opened with no rows in the program (`built` was set, `rowsMade` stayed false), which looked like a bug of the menu. In a QML test the menu has its rows when the throwaway object is kept, and has none when it is destroyed as the harness does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A page, a window or a menu made with the js command keeps its functions and its bindings
- [x] #2 An expression that makes nothing still leaves nothing behind
- [x] #3 A test in which a menu made with the js command opens with its rows, red with the code before, on Qt 6.10.2 and 6.11.2
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep the throwaway object when the expression makes something (rc_eval.mjs, makes()); destroy it otherwise, as before.
2. A QML test that makes an item with a function, a binding and a menu the way HarnessTimers.qml does, and a Node test for which expressions keep the object.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence (2026-12-28): the new case of desktop/tests/tst_rc_eval.qml (a binding, a function and a menu's rows of what an expression made) passes on Qt 6.11.2 and 6.10.2; with the object destroyed as before it fails at the binding (0 instead of 42). desktop/tests/rc_eval.test.mjs: an expression without createQmlObject, createComponent or createObject has its object destroyed as before. People's row menu itself was never wrong: its rows are there in a QML test when the object is kept.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The harness's js command keeps the object it runs an expression in when the expression makes something, so a page, window or menu made that way keeps its functions and bindings. Test harness only; the app is unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
