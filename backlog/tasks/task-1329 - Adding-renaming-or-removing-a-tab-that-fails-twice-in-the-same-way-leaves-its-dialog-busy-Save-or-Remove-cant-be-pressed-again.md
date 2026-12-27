---
id: TASK-1329
title: >-
  Adding, renaming or removing a tab that fails twice in the same way leaves its
  dialog busy: Save or Remove can't be pressed again
status: To Do
assignee: []
created_date: '2026-12-27T17:48:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not run; 0.6.9 has it too. A tab dialog waits for channelTabResultChanged. The second failure of the same change gives channelTabResult the very same text, and a property set to the text it has doesn't signal. So the dialog never hears of it, and stays at saving or removing until it is closed and opened again.

Waiting this way: TabConfigDialog.qml (saving), MeetingTabDialog.qml (busy: rename and remove), Conversation.qml's rename and remove dialogs (saving, removing), ExistingPageDialog.qml (busy), TabConversationPane.qml (starting).

The outcomes are made in backend_app_host.rs (channel_tab_change, tab_added, add_website_tab). A number that is another one for each outcome would make each of them a change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each outcome of a tab change reaches the dialog that waits for it, also when it has the same text as the one before
- [ ] #2 After a second equal failure each of the dialogs shows its failure and can be used again
- [ ] #3 A test gives two equal failures and is red without the fix
<!-- AC:END -->
