---
id: TASK-1225
title: >-
  A screen reader's press works on every button, not only on those with their
  own handler
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-26T21:57:00Z'
labels:
  - accessibility
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Many of OST's button-like QML items (role Button, MenuItem, CheckBox and the like) have an accessible role and name but no accessible press action of their own: a rough count on main finds about 1,500 such items with no onPressAction in their own block (some get one from an enclosing item, so the real number is lower). A screen reader or other assistive technology that presses one of them gets nothing, though a mouse click works. The account menu's "Sign out" row (TitleBar.qml) is one: it has role Button and the name "Sign out", only a TapHandler, and no keyboard focus.

TASK-0662 added press actions to the named controls one by one, and TASK-0857's check asks for role and name but not for the action. Fixing 1,500 items one by one is not the way.

Idea to examine first: one central place. Chrome does this for Teams: an accessible press on something clickable without its own action becomes a click there. In Qt that can be an accessible interface installed with QAccessible::installFactory, or a synthesized click at the item's centre when no pressAction handler is connected. Conditions: the item is visible and enabled and not covered by a dialog; it never acts twice where a handler exists; only roles that promise a press.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Pressing through AT-SPI does what a click does on five controls that have no press handler today, among them the account menu's Sign out
- [ ] #2 Controls with their own press handler act exactly once when pressed through AT-SPI
- [ ] #3 Nothing happens when a disabled item, or one covered by a dialog, is pressed through AT-SPI
- [ ] #4 qml_keyboard.py counts the button-like items that can't be pressed, as a baseline that may only shrink
- [ ] #5 The account menu's Sign out is reachable by Tab, and Enter signs out
<!-- AC:END -->
