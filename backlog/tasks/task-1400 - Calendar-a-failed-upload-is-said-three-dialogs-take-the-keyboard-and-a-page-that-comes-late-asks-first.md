---
id: TASK-1400
title: >-
  Calendar: a failed upload is said, three dialogs take the keyboard, and a page
  that comes late asks first
status: To Do
assignee: []
created_date: '2026-12-28T10:31:00Z'
updated_date: '2026-12-31T23:42:00Z'
labels:
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Five things found while TASK-1358 was built, in 0.6.13's code; none lets anything go to another meeting. TASK-1347 may cover part of the second and the fourth on main: look there first. A failed upload or attachment in the meeting form is said nowhere. Email reminder, Upload to and OneDrive don't take the keyboard when they open. With the form in its own window its dialogs open over the main window. Meeting details of a meeting that loads late, or a link for a new meeting, takes the place of a page with typing in it. And with the form in its own window, cancelling its meeting from the main window's tile leaves the form open on a cancelled meeting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An upload or attachment that fails is said, on its own page and when that page is gone. Tested with a red drill
- [ ] #2 Email reminder, Upload to and OneDrive take the keyboard when they open; Tab, Return and Esc act in them only. Tested with a red drill
- [ ] #3 The dialogs of a form in its own window open over that window. Tested with a red drill
- [ ] #4 A meeting's page that comes late, or a new-meeting link, asks Discard event first when the page there has changes. Tested with a red drill
- [ ] #5 A meeting cancelled from the main window's tile closes its form in its own window too. Tested with a red drill
- [ ] #6 Checked live with test accounts
<!-- AC:END -->
