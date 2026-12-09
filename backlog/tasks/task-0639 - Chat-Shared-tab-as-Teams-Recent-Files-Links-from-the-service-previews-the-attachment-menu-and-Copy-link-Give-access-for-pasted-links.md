---
id: TASK-0639
title: >-
  Chat Shared tab as Teams: Recent / Files / Links from the service, previews,
  the attachment menu and Copy link; Give access for pasted links
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T11:55:00Z'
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
- [x] #1 The Shared tab lists the chat's files and links from Teams' service (older than the loaded messages too) under Teams' pills
- [x] #2 The tab has Teams' upload button (Attach cloud files / Upload from this device) and Links folder
- [x] #3 Rows show Teams' previews and the attachment menu, and each action works
- [x] #4 Pasting a link to a file the chat can't open offers Give access / Update access as Teams does
- [x] #5 Checked side by side with Teams desktop; net tests cover the listing
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture Teams 26304's Shared tab (winpc desktop, Teams web as ost-test3): its service request, pills, narrow form, table, Links cards, Media groups, empty state, row menus, Upload.
2. api::chat_shared: Substrate AllFiles AllShared with Teams' headers, paged by Bookmark; drive_action chat_shared.
3. ChatSharedTab.qml replacing the loaded-messages lists; compose hidden on Shared.
4. Pasted SharePoint/OneDrive file links: a card with existing access, CheckPermissions for the chat's people, Teams' banner with Manage access.
5. Live checks on testpc1 WSL as ost-test3; net and unit tests; spec in docs/spec/chat-tabs.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 (winpc desktop as ost-test1, Teams web as ost-test3, 2026-12-09):
- Data: GET substrate.office.com/AllFiles/api/users('OID:{me}@{tenant}')/AllShared?ThreadId=…&ItemTypes=File&ItemTypes=Link&ItemTypes=Media&PageSize=100 (x-anchormailbox, x-client-localtime, client-request-id); {Items, Bookmark, HasMoreItems}.
- Pills Recent / Files / Links / Media; under ~670 px one 'Recent ▾' pill (Recent, Files, Media, Links) and an Upload glyph. Recent: newest pictures + See all, then the table (Name, hover buttons, Date shared, Shared by). Links: 760 x 80 cards. Media: by month. Empty: folder picture, 'No content shared in this chat'.
- AC #2 'Links folder': in 26304 the Links collection is the Links pill (cards with Copy link / Go to chat / More options); there is no separate folder.
- Upload is the Attach popover (Attach cloud files / Upload from this device); what is picked is sent to the chat at once.
- AC #4: 26304 shows no 'Give access / Update access' buttons. A pasted file address becomes a card with 'People with existing access can use the link' and a transient banner: 1:1 'The recipient can’t access this item'; group 'One or more people in this chat and people who join the chat later will need your permission to access this file. Select the file to edit permissions.', with Manage access opening Link settings ('People currently in this chat'). OST does the same (SharePoint CheckPermissions per person).
- Review (agy, four rounds) fixes: Go to chat / Show message leave the tab; buttons take the press; favorites state and Undo; uploads to the tab's own chat; AMS-only pictures; stale access answers dropped; per-tab request tags; Upload only where files are allowed.
- Test data I created (a 1:1 link message, a private OneDrive file) is deleted and purged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The chat Shared tab is Teams 26304's, filled from Teams' own AllFiles service (every page, not only loaded messages): Recent / Files / Links / Media pills and the narrow form, the table with previews and hover buttons, Links cards, Media by month, the empty state, each row's menu (files through FileCardMenu: Open in Browser, Download, Share, Copy link, Favorite; links: Open in Browser, Copy link; pictures: Open, Share, Copy image, Go to chat, Download), and Upload (Teams' Attach popover, sent to the chat at once). A pasted SharePoint/OneDrive file address becomes a file card with existing access; when someone in the chat can't open it (SharePoint CheckPermissions), Teams' banner shows with Manage access opening the card's Link settings. api::chat_shared with unit and net tests; spec in docs/spec/chat-tabs.md. PR #342.
<!-- SECTION:FINAL_SUMMARY:END -->
