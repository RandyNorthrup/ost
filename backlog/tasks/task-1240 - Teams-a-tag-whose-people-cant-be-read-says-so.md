---
id: TASK-1240
title: 'Teams: a tag whose people can''t be read says so'
status: To Do
assignee: []
created_date: '2026-12-27T01:30:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Manage team > Tags: when the fetch of a tag's people fails, OST says nothing. After Chat with group nothing happens, and the tag's page stays empty under "Members (n)". Teams (26334's code) opens a dialog with one sentence and OK after Chat with group, and in place of the tag's page an error page with All tags, a picture, a sentence and Try again. A tag that was deleted meanwhile and one you have no access to have sentences of their own. Found while fixing TASK-0963.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Chat with group: a failed fetch opens a dialog with Teams' sentence and OK, another sentence for a tag that is gone
- [ ] #2 The tag's page: a failed fetch shows an error page with All tags and Try again; a tag that is gone and one without access have their sentences
- [ ] #3 Tests for both, red without the fix
<!-- AC:END -->
