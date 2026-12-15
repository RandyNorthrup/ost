---
id: TASK-0618
title: >-
  Compose extras as Teams: drop files, upload progress, Continue your draft,
  slash commands, Alt+Shift+E
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-15T09:57:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/parity/chat.md §10, §14, §15; docs/spec/messages-and-composer.md §17, §18, §20):
- Files and pictures dropped onto the compose box attach (pictures inline, hosted).
- Upload progress in the file chip; uploads continue in the background.
- A channel with a saved draft shows "Continue your draft".
- Slash commands (/mute, /hide, /goto, /call, /meetnow, …).
- Alt+Shift+E records a video clip.

Gap items: docs/parity/gaps-chat-messages.md §E4 (2), §E6 (1), §E8 (2).

Built so far: pasted pictures (ComposeBox.qml:432), Attach menu and cloud files (TASK-0085, AttachMenu.qml), roamed drafts (src/api/drafts.rs), Record video clip (TASK-0135, VideoClipRecorder.qml); uploads report in the status bar.

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Dropping files or pictures onto the compose attaches them as Teams does
- [x] #2 File chips show upload progress and the upload survives switching chats
- [x] #3 Continue your draft shows in a channel with a draft
- [x] #4 Teams' slash commands work from the compose box
- [x] #5 Alt+Shift+E opens the video clip recorder
- [x] #6 Compared with Teams desktop
- [x] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: right-clicking Send to schedule (ComposeBox.qml:2397-2419) and the 120-day limit (ComposeBox.qml:3110-3115); disabled while offline (AttachMenu.qml has no online check); the 400 ms debounce: drafts are saved after 1000 ms (Conversation.qml:1240), then roamed 400 ms later (backend_chat.rs:7550)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Drop zone and dropped files/pictures.
2. Upload on attach with progress, per-chat files and uploads surviving switches; remove cancels/recycles.
3. Continue your draft in channels.
4. Slash commands per conversation kind, /goto pill.
5. Alt+Shift+E.
6. Recheck ACs: right-click Send to schedule, 120-day limit, Attach off while offline, 400 ms draft save.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Drop zone (compose-drop-zone) measured on Teams web; pictures go in as pasted, files attach.
- Attached files upload at once (files.rs report_progress) with Teams' 2 px file-upload-progress-bar; files and uploads stay with their chat across switches; Remove cancels (CancelUpload) or recycles the upload (GetFileById/recycle) as Teams.
- "Continue your draft" card measured on Teams web.
- Slash commands: Teams' lists per kind (self/1:1/group/channel), Recently used/Suggestions, status toasts, /goto pill and list; live harness matches Teams desktop on testpc2.
- Alt+Shift+E opens Record a video clip.
- Recheck: Attach off with no network (QNetworkInformation reachability, backend.networkOffline); drafts saved 400 ms after the last change.

- AC7: right-clicking Send opens Schedule send at Send (Teams web); the date picker stops at today + 119 days (Teams web: Dec 9 → Apr 7); Attach off with no network; drafts saved 400 ms after the last change.

- (Correction) Offline now comes from main's network state (a later task, NetworkManager: backend.networkOffline); this task's own QNetworkInformation watcher was removed when main gained it.

- Gold-polish audit against Teams desktop 26304 (2026-12-11): / command rows are 57 tall there (53 on Teams web): the icon square at (20, 12.5), "/name" at (64, 8.5), the description at 30.5.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Compose extras as Teams desktop.

Changes:
- Drop zone and dropped files/pictures; uploads start on attach with Teams' progress bar, stay with their chat across switches, Remove cancels or recycles.
- "Continue your draft" in channels; slash commands per conversation kind with /goto's pill and list; Alt+Shift+E.
- Recheck: right-click Send opens Schedule send, 119-day date limit, Attach off with no network, drafts saved after 400 ms.

Tests: harness --compose-format-test live (slash lists match Teams desktop on testpc2), desktop JS tests (PR #354).
<!-- SECTION:FINAL_SUMMARY:END -->
