---
id: TASK-0639
title: >-
  Chat Shared tab as Teams: Recent / Files / Links from the service, previews,
  the attachment menu and Copy link; Give access for pasted links
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
labels:
  - parity
  - desktop
  - files
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' chat Shared tab (docs/parity/files-apps.md §2) lists every file and link shared in the chat (not only loaded messages) under Recent / Files / Links pills, with previews (image, PDF, video), a Preview button, More attachment options (Open in browser, Download, Copy link, Open in desktop app) and Copy link. Sending a link to a file the recipients can't open prompts Give access / Update access. It also has an upload button (Attach cloud files / Upload from this device) and a Links folder (docs/parity/chat.md §8). A file chip in the compose box gets the same permission check, with a "Give access" banner. Confirm the tab's current layout on Teams 26304.
Gap items: docs/parity/gaps-shell-calendar-files.md §13.2 (4 items); docs/parity/gaps-chat-messages.md §B2 Shared tab content, §E4 Give access banner.
Built so far: two lists built from the messages loaded so far (Conversation.qml:5195-5263, TASK-0484); file cards in messages with Teams' preview and menu (TASK-0129, FileCardMenu.qml); the viewer (TASK-0131); cloud attachments' link settings before sending (TASK-0130, CloudAttach.qml, src/api/cloud_attach.rs).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Shared tab lists the chat's files and links from Teams' service (older than the loaded messages too) under Teams' pills
- [ ] #2 The tab has Teams' upload button (Attach cloud files / Upload from this device) and Links folder
- [ ] #3 Rows show Teams' previews and the attachment menu, and each action works
- [ ] #4 Pasting a link to a file the chat can't open offers Give access / Update access as Teams does
- [ ] #5 Checked side by side with Teams desktop; net tests cover the listing
<!-- AC:END -->
