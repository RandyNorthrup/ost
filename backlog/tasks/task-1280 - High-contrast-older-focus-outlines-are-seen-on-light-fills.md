---
id: TASK-1280
title: 'High contrast: older focus outlines are seen on light fills'
status: To Do
assignee: []
created_date: '2026-12-27T05:10:00Z'
labels:
  - qml
  - accessibility
dependencies:
  - TASK-0857
references:
  - desktop/qml/Theme.qml
  - desktop/tests/KeyTestCase.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In High contrast the keyboard's outline is white, also where a control's fill is light there: a white primary button (1.0 to 1) or the light blue #1AEBFF of a hovered or checked one (1.5 to 1). TASK-0857 gave the files with a FocusOutline one place for the colour, Theme.focusRing(over): black on a light fill, white else. About 29 older outlines still write their colours themselves (th.pick("#000000", "#FFFFFF", "#FFFFFF") on a 2 px border):

AgendaTimerRow (2), BarButton, CalendarView (5), CameraPermissionCoachmark (focusStroke), ChatList (ringColor), ComposeBox, Conversation (one outside its FocusOutline), FormatBar (3), HoverBar, LoopCommandingSurface (2), MeetingForm (repeatRow's ring), MeetingOptionsDialog, MessageHost, MessagesLoadError, PeoplePane, PopupCloseButton, PreJoin (2), PreJoinCancelButton, StatusBanner, TitleBar (3).

Found by a text search on main aa9513c17. Which of them lie on a fill that is light in High contrast hasn't been looked at one by one; an outline drawn around an item lies on the page, not on the item's fill. The colour helper comes with TASK-0857's round a.

The same rows also hide icons there, on main today (read in the code, not measured): the row under the mouse is filled with #1AEBFF, but the icon of a button on it only looks at the button's own fill, so it stays white (1.5 to 1). ManageTeam.qml:362 (More), PersonalPeopleView.qml:519 (Chat, Call, More, Copy), MembersView.qml:261 (Remove from team; with the mouse on it the icon is #1AEBFF itself, the row's colour), and the More buttons in TeamAppsView.qml and ManageAppsView.qml. Theme.onFill takes the row in its list too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of these outlines takes its colour from Theme.focusRing, with what it is drawn on
- [ ] #2 In High contrast each has a contrast of 3 to 1 or more on its fill, hovered and checked too (WCAG 1.4.11); a QML test measures it on at least one filled control a file that has one, red before
- [ ] #3 Light and dark look as before
- [ ] #4 In High contrast the icons of the buttons on a row under the mouse have a contrast of 3 to 1 or more on it, in the five files named; a QML test measures it, red before
<!-- AC:END -->
