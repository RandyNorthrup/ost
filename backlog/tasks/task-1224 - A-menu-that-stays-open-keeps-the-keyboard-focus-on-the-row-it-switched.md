---
id: TASK-1224
title: A menu that stays open keeps the keyboard focus on the row it switched
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-26T21:05:00Z'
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
- [ ] #1 On the calendar's real Filter menu, Space on a row switches it and the focus stays on that row; Down then goes on to the next row (test)
- [ ] #2 The same on one of the meeting form's real Categories menus (test)
- [ ] #3 With the same count but other entries (a row of another kind in a row's place), every row shows and acts as its new entry (test)
- [ ] #4 No row keeps a value it read once when it was made (test or a listed review of the row's properties)
<!-- AC:END -->
