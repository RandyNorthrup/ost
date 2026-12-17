---
id: TASK-0869
title: >-
  Test-run guard: cancelling a meeting OST just scheduled is refused (Graph
  rejects the schedule result's event id)
status: To Do
assignee: []
created_date: '2026-12-17T13:02:00Z'
labels:
  - calendar
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a test run, OST's harness guard (src/api/harness_guard.rs) checks who a calendar change reaches before it sends it, by reading the event's organizer and attendees from Graph: /me/events/{id}?$select=organizer,attendees with Prefer IdType="ImmutableId" (calendar::event_people). Cancelling with the id that OST's own schedule result returns (its objectId, 152 characters) fails there with HTTP 400 ErrorInvalidIdMalformed, so the guard refuses the cancel: "Refused in a test run: POST outlook.office.com/owa/service.svc reaches people who couldn't be read".
- Seen on 2026-12-17 (s34), twice, for a test-only meeting ost-test3 had just scheduled; s32's cancel of the same kind of meeting had worked.
- Cancelling the same event with the 68-character id from OST's calendar list worked.
- Live checks that schedule a meeting and cancel it at the end can leave the test meeting behind.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The guard reads an event's people whichever id form the request carries: the schedule result's OWA id is converted first (Graph translateExchangeIds), or the event is found by its iCalUId
- [ ] #2 Cancelling a meeting by the id OST's schedule result gave works in a test run when everyone it reaches is a test account, and is still refused when someone isn't
- [ ] #3 A test covers the id conversion or lookup, with an id of the form that failed
<!-- AC:END -->
