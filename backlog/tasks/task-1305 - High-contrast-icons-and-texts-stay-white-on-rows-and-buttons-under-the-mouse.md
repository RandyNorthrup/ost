---
id: TASK-1305
title: 'High contrast: icons and texts stay white on rows and buttons under the mouse'
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:11:00Z'
updated_date: '2026-12-27T23:28:00Z'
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
- [x] #2 A lint finds an icon or text on a fill that turns light in High contrast without Theme.onFill; its baseline can only shrink, and its own test shows a planted one red
- [ ] #3 QML tests measure 3 to 1 or more for icons and 4.5 to 1 for texts in High contrast, with the mouse on it and checked, on at least one control in each of the ten files with most of them; red before
- [ ] #4 Light and dark look as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A lint for icons and texts on a fill that is light in High contrast, with a baseline that only shrinks
2. The chats and the search, then calls and meetings, then files, people and apps, each with a test that measures
3. The recaps and the calendar, when the branches that change those files are in
4. A look at the running app in High contrast
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1207): everything but the calendar and the recaps.
- tools/lint/qml_ink.py and its 25 tests: an icon or a text on a fill that Theme.qml makes light in High contrast, without Theme.onFill. It looks inside a fill, beside one that covers their parent or is a row's ground, in a file's own component on a lit row (a button on it asks for its own fill and the row's), and at each case of a color once one case asks. It also finds the opposite, black on what stays black. The count per file only shrinks; `// ink: <why>` exempts one.
- The search of 2026-12-27 counted 383. The lint reads more shapes; what is left on this pull request's head is 141 in 17 files: MeetingRecapsView 32, MeetingForm 27, CalendarView 16, EventsView 15, PersonalEventPage 7, ChannelMeetingsPane 6, OutlookFormPane 6, OutlookEmailReminder 5, RecapWindow 5, OutlookEditorSettings 4, and 3 or fewer in AudioRecapPlayer, EventPeoplePicker, OutlookNewCategory, OutlookUploadTo, RecapShareDialog, RecapCard and RecapTab.
- No fault, each with its reason in the code (`// ink:`): the device rows, the chosen card and the join menu of the pre-join screen, which lie on black areas of their own; a menu's headings and the arrow part beside a label; a heading in Loop's command list; the band over an event's picture; OneDrive's icons with colors of their own; the skill tiles of the work plan, dark in High contrast too; the check boxes on the chosen card of a channel's notifications.

#2: done. The baseline fails on a count that grows, and the lint's own tests plant one finding of each kind.
#3: open. tst_chat_, tst_meetings_, tst_files_and_apps_ and tst_lists_in_high_contrast.qml measure lit rows, buttons and switches, in the picture for texts and in the color asked for against the drawn fill for icons (QML tests draw no icons). They were red on the views as they were. Of the ten files with most findings the calendar's and the recaps' have none yet.
#4: open until the calendar and the recaps are in. Light and dark: this pull request's 106 changed QML files were compared with main's, with onFill, hc and pick read as light and dark take them. 97 are the same but for ids and the new row properties; in the other nine the changed lines were read and give the same colors.
Not looked at yet in the running app on a real screen.
<!-- SECTION:NOTES:END -->
