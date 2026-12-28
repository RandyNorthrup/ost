---
id: TASK-1224
title: A menu that stays open keeps the keyboard focus on the row it switched
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-26T21:05:00Z'
updated_date: '2026-12-26T23:10:00Z'
labels:
  - accessibility
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
MenuPopup makes its rows from the items array itself (model: root.rowsMade ? root.items : []). A row with persist or toggle keeps the menu open. Where the caller's items are a binding on what those rows switch, each switch makes a new array, and the Repeater makes every row anew, the focused one too: the keyboard focus leaves the menu after every switch. On main today: the calendar's Filter menu (fLeaf and fUnselect rows, persist), its time-scale menu (persist), and the meeting form's three Categories menus (checked from eventCategories, persist). TASK-0857.02 found the same on Outlook's switch menus and fixed it there by count (the rows stay; only their values change).

Two things for the fix. The rows differ in kind (section, divider, leaf, submenu, toggle), so every property of a row has to follow items[index], also when the count stays the same but the entries change. And anything a row reads once (Component.onCompleted, a value copied at creation) would go stale once the rows are no longer made anew.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 On the calendar's real Filter menu, Space on a row switches it and the focus stays on that row; Down then goes on to the next row (test)
- [x] #2 ~~The same on one of the meeting form's real Categories menus (test)~~ Not needed: MenuPopup already gives the focus back to the row that was switched (since TASK-0362). The task was filed from reading the code; the test shows the behaviour on main.
- [x] #3 ~~With the same count but other entries (a row of another kind in a row's place), every row shows and acts as its new entry (test)~~ Not needed: MenuPopup already gives the focus back to the row that was switched (since TASK-0362). The task was filed from reading the code; the test shows the behaviour on main.
- [x] #4 ~~No row keeps a value it read once when it was made (test or a listed review of the row's properties)~~ Not needed: MenuPopup already gives the focus back to the row that was switched (since TASK-0362). The task was filed from reading the code; the test shows the behaviour on main.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Run the case on main first with a test on the real Filter menu; fix only if it fails.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1: desktop/tests/tst_menu_switch_keeps_focus.qml on the real Filter menu passes on main 169e81628 (Space on Appointments switches it, the focus is back on that row, Down moves on with the focus); drill H1 (MenuPopup's onItemsChanged without its 'if (opened) Qt.callLater(focusCurrent)') is RED as written, at 'the focus on the switched row' (the focus left on the popup item).
#2-#4 struck in the coordinator's wording (2026-12-26). Their old wording: #2 The same on one of the meeting form's real Categories menus (test). #3 With the same count but other entries (a row of another kind in a row's place), every row shows and acts as its new entry (test). #4 No row keeps a value it read once when it was made (test or a listed review of the row's properties).
Open: the rows are still made anew after a switch, so whether a screen reader reads the row twice isn't shown; that belongs to the look at every button with a real screen reader (its own task).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
No change to the app: MenuPopup already gives the keyboard focus back to the row a switch was made on (since TASK-0362). A new QML test on the calendar's real Filter menu guards it (red without that line, drill H1); the criteria about rebuilding the rows were struck as not needed.
<!-- SECTION:FINAL_SUMMARY:END -->
