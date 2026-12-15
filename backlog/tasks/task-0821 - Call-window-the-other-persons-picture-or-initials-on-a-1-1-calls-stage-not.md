---
id: TASK-0821
title: >-
  Call window: the other person's picture or initials on a 1:1 call's stage, not
  ?
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-15T05:39:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the same run (OST placed the 1:1 call with --call-person=<OST Test 2's id>) the stage's avatar showed "?": CallWindow.qml's stage Avatar takes its name from win.peer and its picture from callBackend.callPeerId, and Avatar asks for no picture and draws "?" while the name is empty. Teams shows the person's photo, or their initials when they have none. Find which call paths leave the 1:1 peer's name empty (a call placed or answered by id alone: the harness, a link, the calls list?), fill it in from the person's profile or the call's roster once known, and show the photo or initials as Teams does. It may not need Teams at all if it's a missing name or initials fallback.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause is found: which 1:1 call paths leave the other person's name empty
- [ ] #2 A 1:1 call placed or answered by id alone shows the other person's photo, or their initials when they have none, as Teams 26334 does
- [ ] #3 A test covers the name filled in after the call starts
- [ ] #4 Checked live against Teams 26334
<!-- AC:END -->
