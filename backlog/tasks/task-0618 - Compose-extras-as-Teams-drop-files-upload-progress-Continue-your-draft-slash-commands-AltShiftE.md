---
id: TASK-0618
title: >-
  Compose extras as Teams: drop files, upload progress, Continue your draft,
  slash commands, Alt+Shift+E
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T02:57:00Z'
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
- [ ] #1 Dropping files or pictures onto the compose attaches them as Teams does
- [ ] #2 File chips show upload progress and the upload survives switching chats
- [ ] #3 Continue your draft shows in a channel with a draft
- [ ] #4 Teams' slash commands work from the compose box
- [ ] #5 Alt+Shift+E opens the video clip recorder
- [ ] #6 Compared with Teams desktop
- [ ] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: right-clicking Send to schedule (ComposeBox.qml:2397-2419) and the 120-day limit (ComposeBox.qml:3110-3115); disabled while offline (AttachMenu.qml has no online check); the 400 ms debounce: drafts are saved after 1000 ms (Conversation.qml:1240), then roamed 400 ms later (backend_chat.rs:7550)
<!-- AC:END -->
