---
id: TASK-1339
title: A file's share dialog takes a late answer meant for the file it showed before
status: To Do
assignee: []
created_date: '2026-12-27T19:15:00Z'
labels:
  - bug
  - qml
  - files
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OneDrive's share dialog asks SharePoint for a file's people and links and sends its changes, and takes every answer that comes while it is open, without asking which file it was for. Close it on file A and open it on file B while A's answer is still on its way: B's page then shows A's people and links, and the next role change goes to B with A's person; or A's refusal is said on B's page. Several of these dialogs exist at once (one per file menu) and hear each other's answers too. Seen in the code on 2026-12-27, not yet in the app; older than TASK-1298.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An answer that belongs to another file or to another of these dialogs changes nothing on the page that is open
- [ ] #2 Closed and opened again on the same file, a change that goes through late still shows in its people and links
- [ ] #3 A QML test for a late reading and one for a late refusal fail without the change (red drill)
<!-- AC:END -->
