---
id: TASK-0638
title: >-
  Files as Teams: create Word, Excel and PowerPoint files by name, drag-and-drop
  upload with progress, channel Shared tab In Post / In library and its commands
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T12:25:00Z'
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
- [x] #1 Create or upload in OneDrive and the channel Shared tab offers Teams' file types; a named Word, Excel or PowerPoint file is created and opens as Teams opens it
- [x] #2 Dropping files on the OneDrive list or a channel's Shared tab uploads them with Teams' progress UI
- [x] #3 The channel Shared tab shows Teams' In Post / In library split (if Teams 26304 still has it) and More commands, each working
- [x] #4 Checked side by side with Teams desktop; net tests cover file creation and uploads
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture Teams 26304's Create or upload (OneDrive and a channel library) on testpc1 / winpc: menu items, the name dialog, SharePoint's create calls from Teams' frames, the upload notice, drag and drop, the channel Shared tab's toolbar and ··· menu.
2. api::create_files: CreateDocumentAndGetEditLink with Teams' template types, AddUsingPath for text, Markdown and Add shortcut, Forms' address.
3. FilesBackend.upload_to with progress (drive_upload_progress); CreateFiles.qml; OneDriveView and ChannelFiles menus, drops and notices.
4. Unit and net tests; live check on testpc1 WSL as ost-test3; spec in docs/spec/file-actions.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 (testpc1 Windows 11 and winpc, ost-test1, 2026-12-09):
- Menu: Folder | Files upload, Folder upload | Word document, Excel workbook, PowerPoint presentation, OneNote notebook, Forms survey, Visio drawing, Markdown document, Text document, Link; a channel adds | Edit New menu, Add Template.
- {site}/_api/web/GetListUsingPath(DecodedUrl=@a1)/CreateDocumentAndGetEditLink(fileName,folderPath,documentTemplateType,templateUrl): Word 1, Excel 2, PowerPoint 3, OneNote 4, Visio 8. OneDrive sends the typed name; a channel library sends '' and SharePoint names the file (Document.docx, Book.xlsx).
- Text/Markdown fail in Teams' OneDrive ('document type is not valid'); the library adds them with Files/AddUsingPath, which OST uses in both. Link = SharePoint's Add shortcut (a .url Internet shortcut).
- Upload notice: ODSP's dark toast 'Uploading <b>name</b> to My files' with a 2 px bar, then 'Uploaded …'; no drop mark while dragging.
- AC #3: Teams 26304's channel Shared tab has no In Post / In library split (checked on testpc1 and winpc), so none was added; its ··· menu (Add shortcut to OneDrive ▸, Forms, Download, Edit in grid view, Export to Excel, Workflows, Integrate ▸, Sync, Open in SharePoint, Add Document Library) is built: Download zips, Forms makes a form, Sync says the sync app isn't available on Linux, the SharePoint-only experiences open the library in SharePoint.
- OneDrive open times (scoreboard rows) are untouched: the listing code paths didn't change.
- agy review fixes: one-pass toast title, control characters refused in Add shortcut, folder sizing off the GUI thread, per-view tags, folder upload progress.
- Every test file made was deleted, OneDrive's recycle bin purged, and the channel's site recycle bin entries purged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Create or upload in OneDrive and a channel's Shared tab has Teams 26304's menu: Word, Excel, PowerPoint, OneNote, Visio (SharePoint's CreateDocumentAndGetEditLink with Teams' template types; OneDrive asks for the name in Teams' dialog, a channel lets SharePoint name it; the new file opens as OST opens files), Forms survey, Markdown and Text documents and Link (AddUsingPath), plus Edit New menu and Add Template for a channel. Files upload, Folder upload and drops upload through FilesBackend.upload_to with ODSP's progress toast. A channel's Shared tab has Teams' ··· commands; Teams 26304 has no In Post / In library split, so none was added. api::create_files with unit and net tests; spec in docs/spec/file-actions.md. PR #335.
<!-- SECTION:FINAL_SUMMARY:END -->
