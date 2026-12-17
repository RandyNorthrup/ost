---
id: TASK-0835
title: >-
  Calendar harness: --calendar-test and --cal-cancel use a unique subject per
  run and find the event by its id, not its subject
status: To Do
assignee: []
created_date: '2026-12-15T15:40:00Z'
labels:
  - calendar
  - harness
  - test
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The v0.6.0 release check (2026-12-15) reported a silent cancel that wasn't one. OST Test 3 had two "OST calendar test: created from OST" meetings, both made by --calendar-test (which always makes that subject at tomorrow 3 PM) at 10:16 and 14:16 UTC. --cal-cancel opened the first one by subject and cancelled it: CancelCalendarEvent answered NoError, the cancellation went to the attendee at 14:58:08 UTC, and the listing dropped from 4 events to 3. Its check ("CALTEST cancelled": is any event with that subject left?) then found the other meeting and said false. A rerun of the release candidate on a uniquely named meeting cancelled at once (200 Success/NoError; the organizer's event gone and the attendee's "Canceled:" within 30 s). The harness should make each run's meeting unique and follow the event it acted on by its id.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 --calendar-test makes its meeting with a subject unique to the run (a stamp in the title) and logs the made event's id
- [ ] #2 --cal-cancel remembers the id of the event whose page it opened and its CALTEST cancelled line checks that id (gone, or is_cancelled), not any event with the subject
- [ ] #3 When more than one event has the subject, --cal-cancel logs CALTEST cancel ambiguous <n> and the ids instead of picking one silently
- [ ] #4 A test covers two same-subject events: the check follows the cancelled one's id and reports true
<!-- AC:END -->
