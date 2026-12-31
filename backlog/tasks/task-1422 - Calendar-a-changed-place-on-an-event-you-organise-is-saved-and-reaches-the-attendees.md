---
id: TASK-1422
title: >-
  Calendar: a changed place on an event you organise is saved and reaches the
  attendees
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-31T03:38:00Z'
updated_date: '2026-12-31T04:04:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Change the place of an event you organise, press Send, and OST says the update went. The place isn't saved.

Seen live on 2026-12-31 with a harness build of main (761bd0da87), on a work account's Teams meeting with one attendee: the place was typed into the event's page and sent. Outlook's service accepted the update and the event got a new version, but three minutes later Microsoft Graph still read an empty place. No update mail stood in Sent Items, and the attendee's copy was unchanged.

OST sends Outlook's `UpdateCalendarEvent` with the new place in the field `Location` (src/api/calendar.rs, update_event_request_if). Most likely the service ignores that field. The only request with a place we have from Teams itself, a room taken off a meeting (TASK-0863), carries `Locations`, a list. That is still a guess: Teams' own request for a typed place hasn't been read yet.

It concerns a work account's own events and Teams meetings, when their place is typed, changed or cleared later. A new meeting's second Save, after a first one that failed, takes the same path. New events, channel meetings and personal accounts take another one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' own request for a typed place on an existing event is noted, with the Teams version it was read in
- [ ] #2 A place typed, changed or cleared on an existing event you organise is saved: read back at the organizer and at an attendee, and the attendee gets the update mail
- [ ] #3 An update whose result doesn't show the change isn't reported as sent
- [ ] #4 Every field an event update sends is listed as seen in Teams' own request, read back live, or neither; a field that is neither has a check or a task of its own
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-31, two rows of the field list settled by reading. Start and End without StartTimeZoneId and EndTimeZoneId: a series keeps its own zone when OST changes its time, also in another zone than the mailbox's (slot tz5, 2026-12-25, mailbox Pacific, two series in Eastern: after the change Graph still read Eastern Standard Time for the event and for its repeat), so its meetings follow that zone's clocks; a meeting after the change of the clocks was read back only for a new series (TASK-1004), not after an edit. IsAllDayEvent: in Teams' own request when an appointment is dragged (docs/spec/calendar.md, Moving an event); how OST sends an all-day event's days looks wrong for a series and has a task of its own.
<!-- SECTION:NOTES:END -->
