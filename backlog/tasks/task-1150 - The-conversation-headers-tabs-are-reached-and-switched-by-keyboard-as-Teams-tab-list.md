---
id: TASK-1150
title: >-
  The conversation header's tabs are reached and switched by keyboard, as Teams'
  tab list
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-25T12:38:00Z'
updated_date: '2026-12-25T21:09:00Z'
labels:
  - qml
  - accessibility
  - keyboard
dependencies:
  - TASK-0857
priority: medium
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's conversation header tabs (Conversation.qml's tab Row: one Item per tab with a TapHandler, then "+N" for the tabs that don't fit and Add a tab) take no keyboard focus: Tab never reaches them, the arrow keys do nothing, Enter and Space select nothing, and a screen reader finds no tab list (found 2026-12-24 18:49 UTC). Teams' chat and channel headers have a tab list reached and switched by keyboard. Its model is measured on a test PC first, then OST's strip is built with TASK-0857's RovingRow (#760), in chats, channels and pop-out windows alike. Not part of TASK-1110.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' header tab list is measured on a test PC and written in the task with the Teams version: where Tab and Shift+Tab enter and leave it, what the arrow keys, Home and End do, whether the selection follows focus or waits for Enter/Space, and how "+N" and Add a tab are reached
- [ ] #2 OST's header tabs (chat, channel and pop-out) follow that model: one Tab stop with RovingRow's arrow keys, Enter and Space select where Teams' selection doesn't follow focus, and "+N" and Add a tab are reachable as in Teams
- [ ] #3 Each tab is a page tab (Accessible.role PageTab) named by its label, the strip a page tab list, and the selected tab says it is selected
- [ ] #4 A QML test asserts #2 and #3 (the Tab stops through the header, arrows/Home/End moving and selecting as Teams', a tab under "+N" reached), red by a drill; Conversation.qml's qml-keyboard baseline shrinks; the look and the mouse behaviour don't change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams' model from test-infra's teamsorder (2026-12-25 12:48 UTC, testpc1, a 1:1 chat's header, ~/.cache/ost-agents/testinfra/pt2/teams/teams-tabs.jsonl): the tabs and Add a tab are one tablist (role tab each); Right/Left move the focus only (the selected tab stays "Chat"); End goes to Add a tab, Home to the first tab; Tab leaves to the header's next control (Audio call); Shift+Tab from there comes back to the tab the focus left (also the selected one there). Not measured yet: the arrows at either end (stop or wrap), Enter/Space on a focused tab, where Tab enters after the focus left a tab other than the selected one, "+N" in the order, a channel header and the Teams build.
2. Conversation.qml's tab Row becomes a RovingRow (TASK-0857) over the tabs, "+N" and Add a tab: one Tab stop landing on the selected tab, arrows/Home/End move the focus only, Enter/Space select (website tabs and tab menus as a click does); the strip a PageTabList; a focus ring as RovingRow's other users.
3. QML test with real key events on Conversation.qml (chat, channel, pop-out), a tab under "+N" reached; red drills by name; the qml-keyboard baseline for Conversation.qml shrinks.
4. The unmeasured points measured on a test PC before #1 is ticked; the code follows them.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#987): the header's tab strip as Teams' tab list by keyboard (one Tab stop, arrows/Home/End move the focus only, Enter/Space open, menus by keyboard with the outline, "+N" and Add a tab reached), a page tab list for screen readers (#2-#4 on what teamsorder measured); #1's full measurement is tabs1150 at 20:55 UTC.

#1 measured 2026-12-25 21:00 UTC on testpc1, Teams 26334.1708.5530.6563 (WebView2 159.0.4402.78), the header of the group chat "OST TEST 908" (3 participants), signed in as Test 1 (tabs1150; readings in meetx's t1150/teams-tabs1150.jsonl): the tabs Chat, Shared, Notes, Recap and Add a tab are one tablist, each role tab. Home goes to the first tab, End to Add a tab; Left and Right move the focus only (the selection stays) and go round at either end (Left on Chat to Add a tab, Right on Add a tab to Chat). Enter or Space selects the focused tab. Shift+Tab from the strip goes to Name group chat, Tab to Meet now (Chat actions); back in, the focus lands on the selected tab, also after the arrows had left it on another one. The menu key and Shift+F10 open no menu on Chat or Shared. At 1000 px Recap goes under "1 more tabs." (tab-overflow-button, role tab, in the tablist), in the arrow order before Add a tab. Channel: as the chat's, not measured (Test 1 has no team).
<!-- SECTION:NOTES:END -->
