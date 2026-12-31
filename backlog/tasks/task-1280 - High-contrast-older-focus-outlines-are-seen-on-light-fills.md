---
id: TASK-1280
title: 'High contrast: older focus outlines are seen on light fills'
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T05:10:00Z'
updated_date: '2026-12-31T23:54:00Z'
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
- [x] #1 Each outline that can lie on a fill that is light in High contrast takes its colour from Theme.focusRing or Theme.onFill, with what it is drawn on
- [x] #2 In High contrast each has a contrast of 3 to 1 or more on its fill, hovered and checked too (WCAG 1.4.11); a QML test measures it on at least one filled control a file that has one, red before
- [x] #3 Light and dark look as before
- [x] #4 In High contrast the icons of the buttons on a row under the mouse have a contrast of 3 to 1 or more on it, in the five files named; a QML test measures it, red before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
List every 2 px focus border with what it lies on; give those on a light fill Theme.focusRing or Theme.onFill; measure each as drawn, by keyboard and under the mouse.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Which outlines change. All 199 focus borders in desktop/qml were listed (a script over the QML objects, with their fill and margins) and the 2 px ones read one by one. 45 places in 26 files can lie on a fill that is light in High contrast; they take their colour from Theme.focusRing (black or white) or from Theme.onFill where light and dark have another colour (the chat list, and outlines in the text colour). 19 had it before and Drafts got it since (TASK-0857).

Criterion #1 is corrected (2026-12-31): it said "each of these outlines", from a list made by a text search. The ones named here keep their colour, for one of three reasons:
- it lies around its control, on the page: CalendarView, Conversation, EffectTile, FormatBar's swatches, MenuPopup, SettingsView's page list, TitleBar and others;
- its control has no fill in any state: BarButton, HoverBar, MessageHost, MeetingOptionsDialog, PreJoin, SettingsParts' check and radio rows, WorkPlanCard, WorkPlanSetup, ShareZoomButtons;
- its fill is black in High contrast: OutlineDropdown, PolicyBanner, ChannelCalendarTab.
Text fields show their focus with their own line and aren't part of this.
Two more than the search had found: MeetingRecapsView's checkbox and AgendaTimerRow's resize handle.

The chat list. Teams 26334 outlines a focused row in #1AEBFF in High contrast, also the open one, which has that same fill (TASK-0763): it can't be seen there. OST keeps Teams' colour on a black row and is black on a filled one. This differs from Teams on purpose.

Measured (offscreen, Qt 6.11.2 and 6.10.2; the outline as drawn against what is drawn beside it):
- #2: tst_outlines_in_high_contrast.qml, 16 tests, 14 of them red without the change: 1.0 to 1 on white buttons (Retry, Ring, Continue, Open browser, Insert), 1.5 on #1AEBFF. tst_list_outlines_in_high_contrast.qml, 14 tests: without it red for the chat list (1.0), Activity, Mentions, Followed threads, the app bar, People's and the people pane's suggestions, a picked shared file, Loop's bar, the agenda and a recap's checkbox (1.5). One test more each in tst_compose_toolbar_keys.qml and tst_settings_view_rows.qml, red without it.
- #3: each changed line's old colour equals what the helper gives in light and dark, compared by a script over the diff; the rest are new ids and comments, and the agenda's outline, which moves only in High contrast.
- #4: two changes on main fixed the icons while this waited (e1f53bdc9f and ecf24083f6). The tests that hold it come with this, in the keyboard tests of ManageTeam, MembersView, PersonalPeopleView, TeamAppsView and ManageAppsView, all five red without a fix (1.5), and of StoreView, which had the same fault.
Not looked at in the running app.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In High contrast every keyboard outline that can lie on a light fill is seen there, 3 to 1 or more: 45 places in 26 files take their colour from Theme.focusRing or Theme.onFill. Two new test files compare the outline as drawn with what is drawn beside it.
<!-- SECTION:FINAL_SUMMARY:END -->
