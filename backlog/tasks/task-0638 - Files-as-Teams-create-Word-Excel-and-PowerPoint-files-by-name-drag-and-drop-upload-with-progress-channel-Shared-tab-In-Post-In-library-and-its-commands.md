---
id: TASK-0638
title: >-
  Files as Teams: create Word, Excel and PowerPoint files by name, drag-and-drop
  upload with progress, channel Shared tab In Post / In library and its commands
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
Teams (docs/parity/files-apps.md §1, §3): OneDrive's Create or upload offers new Word / Excel / PowerPoint files (pick a type, enter a name, Create; the file opens for editing); files dropped on the list upload with progress; a channel's Shared tab splits In Post (files and links from posts) and In library, its New offers Word, Excel, PowerPoint, OneNote notebook, Visio, Forms for Excel and Link, and More commands holds Sync, Open in SharePoint, folder and template upload. Confirm each against Teams 26304 on winpc first (the inventory's sources are support pages).
Gap items: docs/parity/gaps-shell-calendar-files.md §13.1 (2 items), §13.3 (3 items).
Built so far: OneDrive Create or upload with Folder and Files upload (OneDriveView.qml:425), channel Shared tab with Share, Copy link, Add shortcut to OneDrive and Create or upload (ChannelFiles.qml:86-119), uploads to the channel folder (TASK-0421, src/api/channel_upload.rs), share dialog (TASK-0052).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Create or upload in OneDrive and the channel Shared tab offers Teams' file types; a named Word, Excel or PowerPoint file is created and opens as Teams opens it
- [ ] #2 Dropping files on the OneDrive list or a channel's Shared tab uploads them with Teams' progress UI
- [ ] #3 The channel Shared tab shows Teams' In Post / In library split (if Teams 26304 still has it) and More commands, each working
- [ ] #4 Checked side by side with Teams desktop; net tests cover file creation and uploads
<!-- AC:END -->
