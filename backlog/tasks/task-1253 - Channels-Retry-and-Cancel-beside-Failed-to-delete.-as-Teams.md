---
id: TASK-1253
title: 'Channels: Retry and Cancel beside "Failed to delete.", as Teams'
status: To Do
assignee: []
created_date: '2026-12-27T02:40:00Z'
labels:
  - channels
  - messaging
dependencies: []
references:
  - desktop/qml/DeleteFailedNotice.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-1166 a channel post or reply whose delete the service refuses says "Failed to delete." beside its time. Teams 26334 offers two buttons with it; in OST a person has to find Delete in the menu again, and nothing takes the text away except a delete that succeeds.

Read from Teams' code (hashed-assets 70380), not seen live:
- Retry (data-tid message-failed-retry) asks for the delete again. Cancel (message-failed-cancel) gives the delete up: the service is told (useCancelDeleteChannelMessage), the text goes, and a screen reader hears messaging:message_cancel_delete, or message_cancel_delete_failure when that fails.
- Where: for a reply in the header row, right after the text, as two small transparent icon buttons in the error colour (Retry with the name messaging:messages_retryText). For a post apparently in the post's own action bar, there medium-sized and with their words; confirm that before building it.
- A targeted post (visible to one person only) gets the text without the buttons.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A reply whose delete was refused has Retry and Cancel on its name line, a post where Teams draws them
- [ ] #2 Retry asks the service again; Cancel takes the text away and leaves the message as it was
- [ ] #3 Both work from the keyboard and have names for a screen reader
- [ ] #4 A test per button, each red without its action
<!-- AC:END -->
