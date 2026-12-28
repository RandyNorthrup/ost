---
id: TASK-1298
title: >-
  OneDrive's share dialog: More link options shows the default link's settings,
  not that link's
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T14:40:00Z'
updated_date: '2026-12-28T12:19:00Z'
labels:
  - desktop
  - onedrive
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Manage Access, Links: the gear on a link sets the pending scope and role to the link's own and then calls openSettings(), which puts the dialog's defaults over them (OneDriveShare.qml). Link settings then shows the wrong choice as set, so it says something wrong about who can open the file, and Apply sends that. Found by reading the code (TASK-0857, round f); not tried on a real file.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What Teams shows after More link options, and what Apply changes there (that link or a new one), is read first and written down here
- [x] #2 Link settings opens with that link's scope, role, expiration date and password state
- [x] #3 A QML test that fails without the change (red drill)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-27, read in OneDrive's picker code (odsp-web-prod_2026-11-06.005, spofilepickerwebpack 361, 340, 104, 1438 and 2352, public CDN): More link options opens a page of that link, not Link settings. It has the link with Copy and Remove; its role, which only a link for specific people can change (the others say "This setting can't be changed. Create a new link if you need different permissions."); an expiration date for an Anyone link; a new password for a link that has one, with who set it last; the people of the link and Block download. Who the link works for can't be changed there. Apply asks "Change the link setting?", then changes that link: ShareLink with its shareId. It makes no new one. Back with a change asks to save.
- Built: SharedLinkPage.qml in OneDriveShare.qml, for the gears in Links and in a person's Access summary; src/api/shared_link.rs reads a link with its role, password and sign-in rule and sends all of it back with the change, so view without download and Require verification stay as they were.
- Also wrong before: an Anyone link with a password (SharePoint's flexible kind) showed as one for the people you specified. The link's Scope decides now, else AllowsAnonymousAccess and RestrictedShareMembership.
- The rows of a person's Access summary had no name for a screen reader; they have one now.
- Not built, with a task of its own: the people of a link and Block download.
- To look at on a real file: change the date, the role and the password of three links and read back that each kept its address; a password on an Anyone link; what SharePoint says to a date past the organisation's limit.

Built so far (#1243): all three criteria. CI's build and tests and the Coverage run passed at 423e42fc70. The look on a real file named above wasn't made.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The gear on a link in OneDrive's share dialog opens a page of that link, as OneDrive's own dialog does, with its own scope, role, expiration date and password state. Apply changes that link and makes no new one (#1243).

The people of a link and Block download aren't on the page; they have a task of their own.

Not tried on a real file: that a link keeps its address after its date, role or password was changed, a password on an Anyone link, and what SharePoint says to a date past the organisation's limit. A fault found there becomes a task of its own.
<!-- SECTION:FINAL_SUMMARY:END -->
