---
id: TASK-1425
title: >-
  Calendar: another title for an all-day series doesn't move it to the day
  before
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-31T04:01:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by reading the code on 2026-12-31 (main 6015efcacf), beside TASK-1422; not seen live yet.

An update of an event you organise sends Start, End and IsAllDayEvent whenever the form's times differ from the event's. For an all-day event they always differ: Graph gives its start as 00:00 UTC (OST asks for UTC), and the form sends midnight with the PC's offset. The two are compared as moments (update_event_request_if, same_time).

What follows:
1. All events in an all-day series: on_series_day reads the series' first start (00:00 UTC) in the series' zone. West of UTC that is the day before, so a change of the title alone sends Start one day earlier. Example: a series from Saturday December 26 in Pacific time goes out with Start December 25, 00:00 -08:00. split_day has the right reading for "this and all following events" (TASK-1039); this path doesn't use it. It depends on the zone Graph names for such a series: with "UTC" the day stays right. No answer of Graph for an all-day series is on file.
2. A single all-day event: a change of the title alone sends the times too. With the PC and the mailbox in the same zone the day stays the same.
3. A PC in another zone than the mailbox: midnight on the PC isn't midnight in the zone the request names, so the event may land on another day. What Exchange makes of it isn't known.

The code has been like this since at least v0.6.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured first, live and without guests: an all-day series and a single all-day event made in Teams, then another title in OST; the zone Graph names, the days before and after, read back
- [ ] #2 Another title, text or place for an all-day event or series sends no times, and its days stay the same, west and east of UTC
- [ ] #3 A changed day, and a change between timed and all day, lands on the day picked, also with the PC in another zone than the mailbox; read back live
- [ ] #4 Tests for each of these cases, each red on the code before the fix
<!-- AC:END -->
