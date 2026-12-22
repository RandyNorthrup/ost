---
id: TASK-0976
title: >-
  Calendar Meet now: Start meeting after Get a link to share joins that meeting,
  not a new one
status: To Do
assignee: []
created_date: '2026-12-22T08:02:00Z'
labels:
  - desktop
  - calendar
  - calls
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the CI agent while rehearsing on 0.6.0; 0.6.1 (d240b0751) and main (9547f5ec0) have the same code.

In Calendar > Meet now, "Get a link to share" makes meeting A and shows its link. "Start meeting" then makes a new meeting B and joins it: CalendarView.qml's Start button always sends calendarAction("meetNow", {start: true}), which creates a meeting (api::calendar::meet_now). So everyone who opens the shared link waits in an empty meeting A.

The same run logged "Meet now chat update failed: HTTP 404" for the meeting it joined. update_instant_meeting reads the new meeting's chat right after the meeting is made, and the chat service may not have the thread yet. Whether that is the same bug or a second one is to be settled here.

What Teams does (26334, bundle 61988 module 340559; 648378):
- useGetInstantMeetingLink: createOrGetInstantMeetingInfo(meetingTitle) makes the meeting and keeps its eventData in the flyout's state (MeetingLinkObtained).
- useStartInstantMeetingFromLink: starts that same event (instantMeetingOptions.existingEvent), named by its subject.
- Without a link, useStartInstantMeeting makes one meeting.
- createOrGetInstantMeetingInfo has no cache in the service; it always calls createAndGetInstantMeetingEventJoinInfo. So a flyout opened again starts without a link.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After Get a link to share, Start meeting joins the meeting whose link is shown (no second meeting is made), named as Teams names it
- [ ] #2 Start meeting without a link makes exactly one meeting, and a second press while it is being made makes none
- [ ] #3 Closing the panel and opening it again starts without a link, as Teams does
- [ ] #4 The Meet now chat update no longer fails with HTTP 404 on a just-made meeting, or the cause is shown to be separate and tracked
- [ ] #5 Tests: Start after a link joins the same meeting; Start without a link makes one meeting; a red drill shows the tests fail on the old behaviour
<!-- AC:END -->
