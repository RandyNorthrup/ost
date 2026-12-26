---
id: TASK-0899
title: >-
  RSVP as Teams 26334 sends it: its calendar service (the middle tier) first
  with the browser sign-in, Outlook as the fallback
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-19T05:29:00Z'
updated_date: '2026-12-25T19:40:00Z'
labels:
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 answers an invitation from its own pages (the page beside Activity, the meeting chat's RSVP) through its calendar service, the middle tier: `PUT {mt}/v2.0/me/calendars/events/{iCalUId}/respond?eventType=Single|Occurrence|RecurringMaster&eventStartDateTime=…` with `{responseType: Accept|TentativelyAccept|Decline, sendResponse, comment, attendance: None|Follow}` (the coverage agent read it in 26334's bundle, 2026-12-19; docs/spec/calendar.md "RSVP from Teams' own event page"). OST has that request (`respond_mt` in src/api/calendar.rs) but sends it only with the device-code sign-in: with the desktop's normal browser sign-in, `respond_with_time` answers through Outlook on the web's `RespondToCalendarEvent` (the hosted calendar's own request, which is what Teams' calendar card and Outlook's event form send).

Why: the middle-tier path was added for the device-code sign-in, which has no Outlook session (commit eb548c1f1, TASK-0050, "RSVP through Outlook verified"); nothing measured it with the browser sign-in. `crate::api::tabs::middle_tier` gives the middle tier's base and token with either sign-in (Add to my calendar and the meeting tabs use it with the browser sign-in), so it should work there too, but that isn't verified.

What it changes for people: Teams' meeting chat shows its RSVP state from the chat service's userMeetingInfo, which the middle tier's respond updates; Outlook's request may leave that unchanged until the next sync (the coverage agent's 07:35 UTC run on 2026-12-19 records which path OST took and whether the CSA delta carried the change).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With the browser sign-in, Accept, Tentative, Decline and Follow from Teams-style surfaces (the page beside Activity, the meeting chat, the calendar card) go through the middle tier's respond first, Outlook's RespondToCalendarEvent only when it fails; proposing a new time stays on Outlook (then Graph)
- [x] #2 Network tests cover the order: the middle tier answered, the middle tier failing and Outlook answering, an event without an iCalUId going straight to Outlook
- [ ] #3 Checked live with test accounts: the organizer sees the answer, and the meeting chat's userMeetingInfo (the chat service's delta) changes as when Teams answers
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built on cal-rsvp-mt (#770): the browser sign-in answers through the calendar service first; Outlook only after its HTTP error status or when nothing was sent (no token), for an event without an iCalUId, and for a proposed time. A request that got no answer counts only if the event's responseStatus says this answer was given since (30 s allowed for the clocks); otherwise the error stands, so the organizer never gets a second response. Network tests for each case.
Live (cal36, testpc2, 2026-12-19 11:40-11:54 UTC, test accounts, deleted after): OST (a harness build with #770) answered test3's invitation as test2 from Activity's page, RSVP popover, Accept: its log says 'answered through Teams' calendar service'; Graph as test3 then had OST Test 2 accepted. The meeting chat's userMeetingInfo isn't checked: no OST hook reads it (AC #3's second half still open).

AC #3's second half (the meeting chat's userMeetingInfo changing as when Teams answers) is left for the coverage agent's re-measure: its LIST-DEBUG line (#767) logs each meeting chat's RSVP from the CSA sync, so once #770 and #767 are on main a coverage run can tick it.

Task check 2026-12-25 (calendar): the code is on main (#770), #1 and #2 ticked with the tests and the cal36 run above, so In Progress, not To Do. Left: #3, of which the organizer seeing the answer is shown (cal36); the meeting chat's userMeetingInfo changing as when Teams answers waits for the coverage agent's re-measure (LIST-DEBUG, #767). #3 stays unticked until both halves are read.
<!-- SECTION:NOTES:END -->
