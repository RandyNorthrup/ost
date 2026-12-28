---
id: TASK-1249
title: >-
  A chat list section's More button stays while its menu is open, as the rows'
  buttons do
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-27T02:04:00Z'
updated_date: '2026-12-28T00:34:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the chat list, a section's header shows its "..." button (More section options) while the pointer is over the header, by keyboard focus, or while its See read list is open. It doesn't count the open menu itself: once the pointer leaves the header for the menu, the button is gone while its menu is still up.

The rows below do it right: a chat, a channel, a team and a community each keep their button while their menu is open (`menuOpen` in desktop/qml/ChatList.qml).

Where: ChatList.qml, SectionHeader, `showButtons` (shHover.hovered || kbOn(navId) || seeReadOpen). The menu is `sectionMenu`, its section `menuSection`.

Found while reading TASK-1235's patch, and measured in a QML test: menu open, pointer moved off the header, button hidden.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A section's More button stays visible and pressed while its menu is open, wherever the pointer is, and goes once the menu closes
- [x] #2 A QML test opens the menu, moves the pointer off the header and finds the button, then closes the menu and finds it gone; it is red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
SectionHeader's moreOpen counts for its buttons, as menuOpen does for the rows; the icon takes the brand color meanwhile, as a row's. The See read button beside it stays too, as both stay while the See read list is open. Test: test_a_sections_more_button_stays_while_its_menu_is_open in tst_chat_list_hover.qml, red without the fix.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A chat list section's More button stays while its menu is open, and goes when it closes.
<!-- SECTION:FINAL_SUMMARY:END -->
