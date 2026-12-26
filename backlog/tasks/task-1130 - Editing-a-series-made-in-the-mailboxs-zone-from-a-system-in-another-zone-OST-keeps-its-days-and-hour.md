---
id: TASK-1130
title: >-
  Editing a series made in the mailbox's zone from a system in another zone: OST
  keeps its days and hour
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T00:38:00Z'
updated_date: '2026-12-25T06:16:00Z'
labels:
  - calendar
  - timezone
dependencies: []
priority: medium
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
send_event_update (OWA UpdateCalendarEvent) sends a series edit with the system's DaysOfWeek and the mailbox's TimeZoneContext; on_series_day reads in the series' zone. By reading the code, an edit that crosses midnight between the system's zone and the series' zone may move the series a day. tz5 didn't show it, because there the series lived in the system's zone (Eastern, made by the fixed create path). Untested: a series made in the mailbox's zone (Pacific, by Teams or Outlook) and edited in OST on a New York system.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Measured first, live (tz7: testpc1, OST Test 4, mailbox Pacific): a weekly series made through Graph with Pacific; what the server stores (pattern zone, weekday, originalStartTimeZone) read before the edit as the starting point; then edited in OST with TZ=America/New_York for all events, once with a time on the same day in both zones and once with one that crosses midnight between them; Graph's master, pattern and first three occurrences read back against values written down before the run
- [x] #2 Only after the measurement: a fix for what it shows, with unit tests and red drills, or the task closed with the measurement as its result
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure live first (tz7 on testpc1, test4): two Pacific weekly series edited as a whole from New York time, one moved within the day and one across midnight; Graph read before and after against values written down before the run.
2. Fix what it shows, with unit tests and red drills, or close the task with the measurement as its result.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
tz7 uses the build dd4858569 (tz5's): its update path (send_event_update) is the same as in 0.6.5.

tz7, 2026-12-25 05:52–06:02 UTC (testpc1, OST Test 4, mailbox Pacific, build dd4858569): editing a whole weekly series from a PC on New York time kept the weekday and the zone of a Pacific series.
- Two cases, checked on the server: start, pattern, zone and three occurrences each.
  - Moved within the day: Fridays 15:00Z became 16:00Z.
  - Moved across midnight in New York (Sat 1:00 AM): Sat 05:00Z became 06:00Z, which is Friday 10 PM Pacific.
  - Both stayed weekly [friday] in Pacific Standard Time, matching the values written down before the run.
- The suspected wrong weekday did not show up on this build.
- Both events were deleted (HTTP 204), leaving 0 on the server's word. Log: ~/.cache/ost-agents/calendar/tz7/audit/tz7/run.log.
- Not covered, and not a criterion here: a single occurrence edited from another zone, and a series across the clock change (March 14, 2027). Both belong to TASK-1011 #2's live check, which is planned anyway.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Measured live (tz7, 2026-12-25): two weekly series made in Pacific were edited as a whole from a PC on New York time, once within the day and once across midnight. Both kept their weekday, their zone and their occurrences, checked on the server: start, pattern, zone and three occurrences each. No fault was found, so no fix is needed.

The two gaps tz7 doesn't cover are in TASK-1011 #2's live check:
- a single occurrence edited from another zone;
- a series across the clock change (March 14, 2027).
<!-- SECTION:FINAL_SUMMARY:END -->
