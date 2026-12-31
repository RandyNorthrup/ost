---
id: TASK-1422
title: >-
  Calendar: a changed place on an event you organise is saved and reaches the
  attendees
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-31T03:38:00Z'
updated_date: '2026-12-31T20:43:00Z'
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
- [x] #1 Teams' own request for a typed place on an existing event is noted, with the Teams version it was read in
- [ ] #2 A place typed, changed or cleared on an existing event you organise is saved: read back at the organizer and at an attendee, and the attendee gets the update mail
- [ ] #3 An update whose result doesn't show the change isn't reported as sent
- [ ] #4 Every field an event update sends is listed as seen in Teams' own request, read back live, or neither; a field that is neither has a check or a task of its own
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-31, two rows of the field list settled by reading. Start and End without StartTimeZoneId and EndTimeZoneId: a series keeps its own zone when OST changes its time, also in another zone than the mailbox's (slot tz5, 2026-12-25, mailbox Pacific, two series in Eastern: after the change Graph still read Eastern Standard Time for the event and for its repeat), so its meetings follow that zone's clocks; a meeting after the change of the clocks was read back only for a new series (TASK-1004), not after an edit. IsAllDayEvent: in Teams' own request when an appointment is dragged (docs/spec/calendar.md, Moving an event); how OST sends an all-day event's days looks wrong for a series and has a task of its own.

Read live on 2026-12-31, 12:55 to 13:12 UTC (slot s1422, Teams 26334 on testpc2, OST Test 5 organizer, OST Test 2 invited, three Teams meetings, all deleted again):
- Teams, a place typed into an existing Teams meeting, then Send: UpdateCalendarEvent with IsDefaultPreferences and Locations, nothing else. Locations is the whole list: first Teams' own {DisplayName and Id "Microsoft Teams Meeting", IdType "Private", LocationType "Unknown", Annotation "", PostalAddress with empty fields}, then {DisplayName, Id, PostalAddress {LocationSource "None", Type "Business"}} for the typed one. No Location field. Place cleared: Locations with Teams' own entry alone.
- OST as released (Location): the service answers NoError and changes nothing; no mail to Test 2, OST says ok. That is the fault, seen live.
- OST with Locations but without Teams' own entry (the first version of this fix): the place is saved at both, Test 2 gets the update mail, the meeting and its join link stay, but "Microsoft Teams Meeting" is gone from the place at both. So the fix now sends that entry along, first, as Teams does. This last version is not read back live yet; #2 waits for that.
- OST with title, times, text, show as and a cleared place in one save: all saved at both, with the update mail.
- The answer of UpdateCalendarEvent holds only the id, a new ChangeKey and an empty Charm, never the event. The ChangeKey is new even when nothing was saved. So #3 needs a read after the save.
Not measured: Show as in Teams' own request (the slot didn't find Tentative in the open list). The slot's last step typed its text into the middle of the join link; the service then made it an ordinary event. That was the slot's mistake, not Teams' doing.

Tests (cloud, 2026-12-31): 322 engine tests around the calendar and the event form pass, cargo check and both clippys clean. Five drills, all red: the plain Location again, a cleared place sent as one without a name, the places sent twice when a room goes, Teams' own entry counted as a typed place, and Teams' own entry left out. The second and the fourth also turn six tests of a repeated Save red, because each one then sees a changed place.

Built so far (#1674): a typed, changed or cleared place on an existing event goes out as Teams sends it (Locations, with Teams' own entry kept in front of the typed ones). Open: #2, this last version read back live at organizer and attendee (slot s1422b was ready for 2027-01-01 03:45 UTC; it needs OST signed in as a test account, which waits for a sign-in by a person); #3, not saying "saved" when nothing was, as a pull request of its own; #4, the rest of the field list.
<!-- SECTION:NOTES:END -->
