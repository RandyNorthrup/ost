---
id: TASK-1336
title: >-
  Manage Access: what SharePoint refuses is not said (a role, removing a link,
  Stop sharing)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T18:46:00Z'
updated_date: '2026-12-27T19:05:00Z'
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
- [x] #1 A refused role change, link removal and Stop sharing say SharePoint's reason on the page that is open
- [x] #2 A screen reader hears it, and it is gone with the next action or when the dialog opens again
- [x] #3 A QML test for each of the three fails without the change (red drill)
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A refused role, link removal and Stop sharing are said where the person is: under the file's name in Manage Access, beside Apply in a person's Access summary; announced as they show, gone with the next action, when the share form opens or another file. A person's role changes on the page only once SharePoint has taken it. A link's refusal that comes after its page was left is said on the way back. OneDriveShare.qml (ErrorText, change(), roleSent); tst_shared_link_page.qml has a case for each refusal, 29 cases pass on Qt 6.11.2 and 6.10.2, six drills were red at the assertion written down before. Not tried with a real refusal by SharePoint.
<!-- SECTION:FINAL_SUMMARY:END -->
