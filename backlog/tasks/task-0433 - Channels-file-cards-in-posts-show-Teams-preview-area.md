---
id: TASK-0433
title: 'Channels: file cards in posts show Teams'' preview area'
status: To Do
assignee: []
created_date: '2026-12-01T23:35:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in TASK-0423 (2026-12-01): the post window's file cards showed without the preview area Teams draws under the card's head. TASK-0421's test files had been deleted from the channel's folder by then, so a deleted file may simply have no thumbnail. Check that first with a fresh file; fix OST if it really lacks the preview.

Built so far: TASK-0421 drew Teams' file cards (PostFiles.qml, FileCard) in the posts list and post view with previews from the c960x540 thumbnails; the card for a file that has gone (no thumbnail) is drawn without one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 It is established, with a fresh test file uploaded from OST in OST Test Team's test channel, whether the missing preview came only from the deleted test files
- [ ] #2 Posts list, post view and post window file cards match Teams desktop's for that file, preview area included, checked side by side
- [ ] #3 Teams' card for a deleted file is compared with OST's, and OST draws it as Teams does
- [ ] #4 The test file and its post are deleted afterwards
<!-- AC:END -->
