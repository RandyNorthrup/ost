---
id: TASK-0856
title: >-
  Chat header call controls as Teams: tooltips, keyboard access, participants
  button
status: To Do
assignee: []
created_date: '2026-12-17T02:40:00Z'
updated_date: '2026-12-25T17:28:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26304/26334 1:1 chat header (seen live on testpc2, 2026-12-17): a sticky Audio call button (data-tid default-chat-call-audio-button), its chevron "More call options" (dropdown-calling-toggle-more-options-btn) with Video call Alt+Shift+V (chat-call-video-button) and Audio call Alt+Shift+A (chat-call-audio-button), then "View and add participants, N participant" (chat-header-participant-count), Find in chat, Open chat details, More chat options. OST already has the sticky split button, the menu with both items and the Alt+Shift shortcuts (Conversation.qml HeaderAction, Main.qml). Its HeaderAction is a Rectangle with a TapHandler, though: it takes no keyboard focus, shows a tooltip only while disabled, and the next button is named "Start a group chat".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hover tooltips on Audio/Video call and More call options match Teams (text, delay, placement), checked live against Teams
- [ ] #2 The participants button's name, icon and tooltip match Teams ("View and add participants, N participant")
- [ ] #3 The More call options dropdown's items (order, labels, icons, shortcut text, width and placement) match Teams, checked live
- [ ] #4 Side-by-side shots of OST and Teams headers (light, dark) and tests for the dropdown's items and the participants button's name
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Scope (coordinator, 2026-12-17): keyboard focus and keys for HeaderAction (and every TapHandler/MouseArea "button") belong to the lint agent's app-wide rule and batch fixes. This task keeps the header-specific parity: the participants button's name and count, live tooltips, and the dropdown items. Tell the lint agent before touching HeaderAction itself.

Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): not built. #1: Conversation.qml:2880-2885 shows the header's ToolTip only when the action is off, so the 1:1 call button and its chevron have none while enabled. #2: the 1:1 participants button (Conversation.qml:2928) is still named "Start a group chat", with no tooltip. #3 (live): the menu has Video call (video-20, Alt+Shift+V) then Audio call (call-20, Alt+Shift+A); no width is set, none of it checked live. #4: no test covers the call menu or the participants button's name. Live once built: Teams 26334 1:1 chat on testpc2 next to OST, 2 accounts, about 30 min.
<!-- SECTION:NOTES:END -->
