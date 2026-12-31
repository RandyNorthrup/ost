---
id: TASK-1354
title: >-
  Whether a meeting app's tab opens in the side panel is asked of the app, not
  of the tab: an app with several tabs can get a button for the wrong one
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T21:31:00Z'
updated_date: '2026-12-31T03:42:00Z'
labels:
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code and in Teams 26334's on 2026-12-27, not seen live. OST gives a tab its call bar button when its app has any tab with a meeting side panel in that scope (meeting_side_panel, AppFlags::side_panel_in in src/api/tabs.rs). Teams asks the tab itself:

- A tab of the app's own (static): the contexts of the staticTabs entry that has the same entity id.
- A tab that was set up: the first galleryTabs entry.

So for an app with one tab for the side panel and another only for the chat, OST shows a button for both, and the second opens a page that isn't made for the panel.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A listed tab counts as a side panel tab by its own entry in the app's definition: a static one by its entity id, a set-up one by the first galleryTabs entry, as Teams does
- [x] #2 A test with an app that has a side panel tab and a chat-only tab gives a button to the first alone, and is red without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read how Teams decides that a listed tab is one of a meeting's apps.
2. AppFlags: the first gallery tab's side panel and the entity ids of the static tabs with one, instead of the app's answer per scope.
3. Ask them with the tab's own set_up and entity_id, in chat_tab and fill_menus.
4. CallWindow.withPage: the picked app's page only to its own tab.
5. Tests of a chat's and a channel's meeting, and with the real call window.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read again in Teams 26334's code on 2026-12-31: before a tab becomes one of a meeting's apps, Teams looks at that tab's own entry. For a static tab it is the first staticTabs entry with the tab's entity id, and its context must include the meeting side panel. For a tab that was set up it is the first galleryTabs entry, by its context or its meetingSurfaces. No scope is asked for.

OST does the same now (AppFlags::side_panel in src/api/tabs.rs), for chats' tabs and channels' alike. The Apps pane still asks the app as a whole, as Teams' picker does.

An app opened without setup keeps its call bar button when the service lists its tab without an address: the page goes to that tab alone, not to a tab that was set up or to another of the app's (withPage in CallWindow.qml).

Tests: a_tabs_call_bar_button_comes_from_its_own_definition_entry (a chat's meeting and a channel's), channel_tabs_check_each_tabs_own_side_panel_entry, a_tabs_app_is_a_meeting_app_only_with_a_meeting_side_panel, and test_the_picked_apps_page_is_only_its_own_tabs with the real call window.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A meeting app's tab gets a call bar button only when that tab itself is a meeting side panel. Before, one side panel tab gave every tab of its app a button, and the one for a chat tab opened a page that isn't made for the panel. OST asks the tab's own entry in the app's definition now, as Teams 26334 does.
<!-- SECTION:FINAL_SUMMARY:END -->
