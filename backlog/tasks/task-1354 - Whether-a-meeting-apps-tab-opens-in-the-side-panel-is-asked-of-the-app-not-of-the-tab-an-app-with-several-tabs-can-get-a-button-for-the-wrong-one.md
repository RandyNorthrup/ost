---
id: TASK-1354
title: >-
  Whether a meeting app's tab opens in the side panel is asked of the app, not
  of the tab: an app with several tabs can get a button for the wrong one
status: To Do
assignee: []
created_date: '2026-12-27T21:31:00Z'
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
- [ ] #1 A listed tab counts as a side panel tab by its own entry in the app's definition: a static one by its entity id, a set-up one by the first galleryTabs entry, as Teams does
- [ ] #2 A test with an app that has a side panel tab and a chat-only tab gives a button to the first alone, and is red without the change
<!-- AC:END -->
