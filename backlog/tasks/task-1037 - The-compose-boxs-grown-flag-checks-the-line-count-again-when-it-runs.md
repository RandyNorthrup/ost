---
id: TASK-1037
title: The compose box's grown flag checks the line count again when it runs
status: To Do
assignee: []
created_date: '2026-12-23T17:48:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ComposeBox's onLineCountChanged sets root.grown in a Qt.callLater, which runs after the handler that caused it. If the text is emptied in between (a draft loaded and then replaced on a fast chat switch), grown ends up true on an empty box, after the 'length > 0 ... else root.grown = false' line has already run. Check again inside the deferred call: if (input.lineCount > 1) root.grown = true. Coordinator's note after #884.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The deferred call sets grown only if the box still has more than one line
- [ ] #2 A QML test sets two lines and clears them in one handler: grown stays false; a red drill
<!-- AC:END -->
