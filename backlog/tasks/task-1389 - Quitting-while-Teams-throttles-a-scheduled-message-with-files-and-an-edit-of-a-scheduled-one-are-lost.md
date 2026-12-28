---
id: TASK-1389
title: >-
  Quitting while Teams throttles: a scheduled message with files and an edit of
  a scheduled one are lost
status: To Do
assignee:
  - '@test-infra-agent'
created_date: '2026-12-28T07:05:00Z'
updated_date: '2026-12-28T07:06:00Z'
labels:
  - chat
  - compose
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-1002 a scheduled message waits out Teams' throttling (up to four waits of 300 s). Its row shows in its chat meanwhile, and a quit puts it back into its chat's draft. Two ways of scheduling don't have that yet, and a quit during the wait loses what was typed. (1) A scheduled message with files (send_files_in, FilesMessage::send_carried): nothing is noted for a quit, and no row shows in the chat; the status line says 'Uploading ...' until Teams answers, also when the files are up and only the schedule waits. (2) An edit of a scheduled message (edit_scheduled): what the box held is kept only once Teams has answered (edit_drafts::settle), so a quit before that drops the edit; its row does say 'Edit not saved yet'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A quit while a scheduled message with files waits puts it into its chat's draft with its time and its files, those uploaded already as their records
- [ ] #2 A quit while an edit of a scheduled message waits keeps the edit: at the next start it's offered as an edit that wasn't saved is
- [ ] #3 While only the schedule of a message with files waits, its row shows in its chat and says 'Not scheduled yet' after five seconds, as one without files does
- [ ] #4 A test for each, red without the change
<!-- AC:END -->
