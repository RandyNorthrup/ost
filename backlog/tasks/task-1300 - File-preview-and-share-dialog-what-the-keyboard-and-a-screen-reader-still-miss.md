---
id: TASK-1300
title: >-
  File preview and share dialog: what the keyboard and a screen reader still
  miss
status: To Do
assignee: []
created_date: '2026-12-27T14:40:00Z'
labels:
  - desktop
  - keyboard
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Left over from TASK-0857, round f. The preview's text and pages scroll by mouse only. Below its narrow width the comments' row in the More menu has no name for a screen reader. In Manage Access, Groups, Learn more is a link inside a text, which only the mouse opens and the keyboard check doesn't see.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The preview's text and pages scroll by Up, Down, Page Up, Page Down, Home and End, and Left and Right still change the file
- [ ] #2 The narrow menu's comments row has a name
- [ ] #3 Learn more is a Tab stop that Enter opens
- [ ] #4 A QML test for each (red drills)
<!-- AC:END -->
