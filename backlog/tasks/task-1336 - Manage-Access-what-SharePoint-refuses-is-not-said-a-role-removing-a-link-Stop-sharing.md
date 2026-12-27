---
id: TASK-1336
title: >-
  Manage Access: what SharePoint refuses is not said (a role, removing a link,
  Stop sharing)
status: To Do
assignee: []
created_date: '2026-12-27T18:46:00Z'
labels:
  - bug
  - qml
  - files
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a file's Manage Access, a role change, removing a link and Stop sharing can be refused by SharePoint. OneDriveShare.qml keeps the reason in root.error, but the only text that shows it (errorText) belongs to the dialog's first page. In Manage Access and in a person's Access summary nothing is said: the list is read again and looks as before, so the change seems not to have been taken, without a reason. The same goes for a link's change that is refused after its page was left. Seen in the code on 2026-12-27, not yet in the app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A refused role change, link removal and Stop sharing say SharePoint's reason on the page that is open
- [ ] #2 A screen reader hears it, and it is gone with the next action or when the dialog opens again
- [ ] #3 A QML test for each of the three fails without the change (red drill)
<!-- AC:END -->
