---
id: TASK-1109
title: Accessible names without HTML, and no focus stop without a name
status: To Do
assignee: []
created_date: '2026-12-24T16:08:00Z'
labels:
  - a11y
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the TASK-1097 keyboard walk (2026-12-24, linuxlt, ost-test4, harness --tab-walk-probe). A system-message row that takes focus reports its rich text as its accessible name, tags and all (<a href="ost:person:0" style="text-decoration: none; color: #616161">OST Test 2</a> removed ...), so a screen reader reads the markup out. The conversation header's Avatar (an F6 stop) and the calendar's Flickable (where F6 lands) have an empty name, and Search, More list options and that Avatar report role 0. Teams names every stop with plain text and gives each a role.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No focusable item's accessible name contains markup: a message row's name is its plain text (people's names, not tags)
- [ ] #2 Every item that can take focus by Tab or F6 has a non-empty accessible name and a role other than none
- [ ] #3 A test walks Tab and F6 through a signed-in window with a system message, the conversation header and the calendar, and fails on a name with markup, an empty name or role 0 at any stop
<!-- AC:END -->
