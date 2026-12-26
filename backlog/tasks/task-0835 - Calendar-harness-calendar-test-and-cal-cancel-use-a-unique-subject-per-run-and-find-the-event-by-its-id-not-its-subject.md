---
id: TASK-0835
title: >-
  Calendar harness: --calendar-test and --cal-cancel use a unique subject per
  run and find the event by its id, not its subject
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-15T15:40:00Z'
updated_date: '2026-12-25T22:29:00Z'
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
- [x] #1 --calendar-test makes its meeting with a subject unique to the run (a stamp in the title) and logs the made event's id
- [x] #2 --cal-cancel remembers the id of the event whose page it opened and its CALTEST cancelled line checks that id (gone, or is_cancelled), not any event with the subject
- [x] #3 When more than one event has the subject, --cal-cancel logs CALTEST cancel ambiguous <n> and the ids instead of picking one silently
- [x] #4 A test covers two same-subject events: the check follows the cancelled one's id and reports true
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-19 (test-infra): --calendar-test makes its meeting under a run subject ("OST calendar test: created from OST <UTC stamp>") and logs its id; --cal-cancel remembers the id of the event whose page it opened and CALTEST cancelled checks that id; --cal-cancel-id=<id> picks one; two or more events with the subject and no id log "CALTEST cancel ambiguous <n> <ids>" and nothing is cancelled. The matching is in desktop/qml/cal_test_events.mjs (node tests: two same-subject events, the check follows the cancelled one's id). --cal-schedule-cancel (with --cal-schedule) cancels the meeting just made, under the id OST holds then.
- Live 2026-12-19 (testpc1 WSL, ost-test6/ost-test5, test accounts only): each run's subject was its own (…101615Z, …101712Z); --cal-schedule-cancel cancelled its meeting by id ("cancelled true"). The work-week trap: on a Saturday, tomorrow's meetings were never found by --calendar-test (CALENDAR created false) or --cal-cancel, since the default view is the work week, which leaves the weekend out. Both now use CalTestEvents.LOOKUP_VIEW ("week"); a node test pins that it holds weekend meetings and the work week doesn't. Every leftover meeting was removed with --cal-view=week --cal-delete (test5 got the cancellations).
- Hardening from the live slips: tools/testinfra/harness/ost-run-args.sh (OST's arguments from a file, never a shell string; tests) and --cal-test runs ignore the picture-and-quit path.
- Open: AC #1 (the id logged live) and AC #2 (--cal-cancel's own lookup live) need one short slot with the week fix.

- Live 2026-12-19 17:05 UTC: --calendar-test logged CALENDAR created true with the id (AC #1). Live 2026-12-20 17:30-17:33 UTC (#786 head 5c6f96678, testpc1 WSL, ost-test6): --calendar-test made 'OST calendar test: created from OST 20261220T173112Z' and logged its id; --cal-cancel of that subject (no --cal-date) found it ('cancel page true'), cancelled it and checked it by id ('CALTEST cancelled true id …'); a watch of the week of 12-21 saw it absent at three list loads (AC #2). (Tomorrow was in the same week, so the next-week fallback wasn't needed there; its code path is in the harness.)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The calendar harness acts on its own run's event, by id. --calendar-test makes its meeting under a run subject and logs the made event's id; --cal-cancel remembers the id of the event whose page it opened and checks that id (then its iCalUId) for the cancellation, refuses to pick between two events with one subject (CALTEST cancel ambiguous), and looks in the whole week and, without --cal-date, the next week too; --cal-schedule-cancel cancels the meeting just made (the new event with that subject). The lookups use CalTestEvents.LOOKUP_VIEW, the whole week, since the default work week leaves weekend meetings out (a node test pins it). Harness arguments go through tools/testinfra/harness/ost-run-args.sh, and --cal-test runs ignore picture-and-quit. Node tests cover the matching; live checks on 2026-12-19/20 passed AC #1 and #2.
<!-- SECTION:FINAL_SUMMARY:END -->
