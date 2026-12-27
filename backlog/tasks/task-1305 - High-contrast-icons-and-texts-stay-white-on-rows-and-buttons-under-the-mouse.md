---
id: TASK-1305
title: 'High contrast: icons and texts stay white on rows and buttons under the mouse'
status: To Do
assignee: []
created_date: '2026-12-27T15:11:00Z'
updated_date: '2026-12-27T15:12:00Z'
labels:
  - accessibility
  - qml
dependencies:
  - TASK-1280
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In High contrast what is under the mouse, open or checked is filled with the light blue #1AEBFF, and a primary button or a checked box with white. Icons and texts on it must turn black; Theme.onFill(<what it lies on>, <its colour>) does that. Many don't ask it and stay white: 1.5 to 1 on the light blue, 1.0 on white, so a button's icon or a box's check mark goes away just when it is used.

TASK-1280 fixes the keyboard's outlines and the icons in ManageTeam, MembersView, PersonalPeopleView, TeamAppsView, ManageAppsView and StoreView, with tests that were red before. For the rest there is a text search over the QML (2026-12-27, the script goes into tools/lint with this task): 383 icons and texts in 86 files lie on such a fill and don't ask for it. Most in MeetingRecapsView (30), MeetingForm (25), OneDriveView (22), CalendarView (16), MeetingAppsPane (14), EventsView (14), PersonalFilesTab (12) and CloudPicker (10). About 60 of them were looked at in the search's list (the fill beside the icon's colour, not the running app), and most look real, for example the white check mark on a white box in EventsView (Theme.brandFill) and the close buttons' icons. How many of the 383 are false hasn't been counted.

Light and dark don't change: onFill gives the old colour there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every icon and text the search lists is read; the real ones take their colour from Theme.onFill with what they lie on, the others are named in the notes with the reason
- [ ] #2 A lint finds an icon or text on a fill that turns light in High contrast without Theme.onFill; its baseline can only shrink, and its own test shows a planted one red
- [ ] #3 QML tests measure 3 to 1 or more for icons and 4.5 to 1 for texts in High contrast, with the mouse on it and checked, on at least one control in each of the ten files with most of them; red before
- [ ] #4 Light and dark look as before
<!-- AC:END -->
