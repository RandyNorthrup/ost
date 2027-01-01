---
id: TASK-1339
title: A file's share dialog takes a late answer meant for the file it showed before
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T19:15:00Z'
updated_date: '2026-12-27T19:43:00Z'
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
- [x] #1 An answer that belongs to another file or to another of these dialogs changes nothing on the page that is open
- [x] #2 Closed and opened again on the same file, a change that goes through late still shows in its people and links
- [x] #3 A QML test for a late reading and one for a late refusal fail without the change (red drill)
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Each of these dialogs has a name of its own (od<number>) and counts its openings. What it asks goes out as "od12:3:info", the third opening of dialog od12; the core reads what follows the last colon and returns the whole. An answer that isn't this dialog's is dropped, and so is one of an earlier opening. One exception: the same file opened again, and a change of before went through: its people and links are read again.
Everything the dialog asks goes through one function (people and links, a link, an invitation, a role, removing a link, Stop sharing, the people search, a link's settings). Harness step 26 (--share-send) asks through the dialog too. Nothing else in the desktop compares these names with a dialog's.
Tests: desktop/tests/tst_shared_link_page.qml, 40 of 40 on Qt 6.11.2 and 6.10.2. Red drills, 4 of 4 at the assertion written down before: any opening's answer is taken; any dialog's; the same file isn't read again; another file counts as the same. NOT RUN: two files in the app with a slow answer from SharePoint.
<!-- SECTION:FINAL_SUMMARY:END -->
