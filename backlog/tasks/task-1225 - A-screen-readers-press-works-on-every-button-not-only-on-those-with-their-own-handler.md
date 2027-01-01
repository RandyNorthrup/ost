---
id: TASK-1225
title: >-
  A screen reader's press works on every button, not only on those with their
  own handler
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-26T21:57:00Z'
updated_date: '2027-01-01T03:25:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1123): a screen reader's press (AT-SPI's Press action) reaches the buttons, links, menu items, check boxes, tabs, drop-downs and list rows OST draws itself. desktop/src/a11ypress.cpp, installed from main.rs, wires a relay from each attached object's pressAction (toggleAction for what can be checked) to a real press; items that handle the press themselves are left alone.
- A press is refused, and the reason logged once, for a hidden, disabled or switched-off item and for one covered by another item, a popup or a modal popup; menus that close on an outside press are closed first, as Qt closes them.
- Tests: --a11y-press-test, 30 cases offscreen in CI, green at a9f8be2c0 in CI and in a cloud run; the drill that takes the popups' overlay for a click taker fails case_28 alone, as predicted; --a11y-press-test=off must fail at case_01, so the test can't go blind.
- Open: #1, #2 and #3 are ticked once Orca has pressed the controls on a real desktop; #4 (the count in qml_keyboard.py) and #5 (Sign out by Tab and Enter) aren't in this pull request.

Seen with Orca on a real desktop (2026-12-28; a private session, a test build of #1123, a window of OST's own controls made for it: a button, a drop-down, a link, a list row, a plain button and a modal popup):
- AT-SPI's Press, and Return on "press" in Orca's list of actions, each gave exactly one click on the button, the link, the list row and the plain button. Both opened the drop-down, and Press on one of its rows picked it and closed the list.
- With the modal popup open, the button under it was still listed with Press, but neither way clicked it; OST logged "not pressed (under a modal popup)". The button in the popup was pressed once and closed it.
- Not as expected: the button and the link list Press twice (the list row, the drop-down and the plain button once). They still act once.
- Not shown: Orca's own click key (the keypad's divide key). In 8 of 8 tries nothing was pressed and Orca said "left alt", so it may never have got the key; the cause isn't known.
- Not in this look: the account menu's Sign out, a disabled item, and OST's real windows. #1, #2 and #3 stay open for these.
<!-- SECTION:NOTES:END -->
