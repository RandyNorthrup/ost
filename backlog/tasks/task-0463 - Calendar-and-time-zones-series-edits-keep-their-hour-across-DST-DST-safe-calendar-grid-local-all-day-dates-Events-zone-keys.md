---
id: TASK-0463
title: >-
  Calendar and time zones: series edits keep their hour across DST, DST-safe
  calendar grid, local all-day dates, Events zone keys
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T02:15:00Z'
updated_date: '2026-12-03T06:42:00Z'
labels:
  - calendar
  - review
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review batch Q1 (overall-verified batch 3): H5.1 series master projected with the occurrence's fixed offset (subject-only summer edit moves the series 1 h; EWS, personal, channel); H5.2a-e CalendarView day index/minutes across DST, mini-calendar week count, personal all-day floating, Theme.qml date-only parsed as UTC; H5.3 Events zone keys (8 of 25 mapped miss, unmapped send UTC); M5b cached UTC zone on failure; M9e non-Exchange iCalUId chars; M9f mt_event utcOffset on UTC fallback and isAppointment for MRI-only personal meetings; M9j mini-calendar binding broken by its arrows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A subject-only edit to a recurring series in summer keeps the series' start hour (EWS, personal and channel paths)
- [x] #2 Calendar week/month grids place events on the right day and hour in DST transition weeks
- [x] #3 Date-only strings and personal all-day events show on their own local date in every time zone
- [x] #4 Every IANA zone maps to a valid events_tz key, with a coverage test
- [x] #5 A failed time zone lookup is not cached as UTC
- [x] #6 Non-Exchange iCalUIds are accepted; mt_event's utcOffset matches the zone it sends
- [x] #7 The mini calendar keeps following the toolbar after its own arrows are used
- [x] #8 DST unit tests for Los Angeles, Berlin and Sydney, plus JS tests run in several time zones
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. H5.1: project a series master in its IANA zone (Outlook: recurrence/original zone, else mailbox, else system; middle tier: the form's eventTimeZone, else system) via one helper, for EWS, personal and channel paths
2. H5.3: map IANA zones straight to events_tz keys (exact, Windows aliases, legacy links, same-time match, standard offset, Utc); Windows names to keys for event zones
3. H5.2: local_date.mjs (date-only parse, all-day dates, calendar-day index, wall-clock minutes, month weeks) used by Theme, CalendarView, MeetingForm; float personal all-day events in parse_mt_events
4. M5b: cache only a read mailbox zone; M9e: any RFC 5545 iCalUId, encoded OData filter; M9f: utcOffset 0 with the UTC fallback, MRI-only invitees make a meeting; M9j: mini calendar follows the view after its arrows
5. Rust DST tests (LA, Berlin, Sydney spring/fall/winter-summer), zone coverage tests, JS tests in six zones
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked every item on main 6a611f67: all still present (H5.1 three paths; H5.2a/b at CalendarView 843/2058/800; H5.2c mini-cal weeks; H5.2d MT all-day via utc(); H5.2e Theme new Date(date-only); H5.3 events.rs windows_zone replace; M5b TZ OnceCell caches "UTC"; M9e alnum-only iCalUId; M9f utcOffset/isAppointment; M9j shown binding broken by arrows)
- M9 letters read as: e = iCalUId charset (calendar.rs 1450/1480), f = mt_event utcOffset on the UTC fallback and isAppointment for MRI-only invitees (2891-2981), j = mini-calendar binding (CalendarView 1141-1168)
- H5.1: one helper (on_series_day) reads the occurrence's wall time and the master's date in the series' IANA zone. Outlook path: recurrence.range.recurrenceTimeZone, else originalStartTimeZone (now selected), else the mailbox zone, else the system zone. Middle tier (personal, channel): the form's eventTimeZone key (the zone mt_event declares and the middle tier reads wall-clock times in), else the system zone
- H5.3: events_tz::key_for_iana (exact, CLDR-style aliases, legacy links, same-transitions match preferring Etc/GMT keys, same standard offset, else Utc); key_for_windows and zone_named for event zone names
- H5.2: desktop/qml/local_date.mjs shared by Theme, CalendarView and MeetingForm; parse_mt_events floats all-day dates (isAllDayEvent or isAllDay)
- Harness: --cal-edit takes an optional scope and prints the edited events' starts (Main.qml harness block only)

- Tests (GitHub agent build of 3ff243c6, api::): 737 passed, 1 failed: America/Edmonton mapped to YukonSt. Current tzdata ends Alberta's DST changes after 2026 (permanent -06:00), so no listed zone keeps its time; the fallback now prefers this year's winter and summer offsets (MountainSt) before the standard offset
- JS: node --test desktop/tests/*.test.mjs, 63 pass; the local_date cases run in Los Angeles, Berlin, Sydney, Kolkata, UTC and Honolulu. Red drill in Los Angeles with the old formulas: the column after the change is 4 (want 5), "2026-11-20" reads as the 19th, 10:00 on the change day is minute 540, an all-day "...T00:00:00Z" is the 26th
- Live (testpc2 WSL, America/Los_Angeles, OST Test 3, harness build 3ff243c6): --cal-schedule made "OST TEST Q1 DST series", weekly from Mon 2026-10-26 10:00 PDT to 12/28, no attendees. --cal-edit with scope series renamed it (subject only): Send update ok, and this week's occurrence is still 2026-11-30T18:00:00Z (10:00 PST; the old projection moved the series to 11:00). Then --cal-card-cancel with scope series cancelled it; no event with the title remains. Virtual mic ost_q1cal_mic, a throwaway XDG_CONFIG_HOME and BROWSER=/bin/true; all removed afterwards

- Codex on 8723d150: a series starting in the repeated fall-back hour's second pass lost it; an event inside the repeated hour drew 15 minutes. Fixed in 24fe4845 (series offset kept; spanOfDay), with tests. CI green and Codex clean at 24fe4845
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Calendar times hold across DST, Teams' Events get valid zone keys, and dates show on their own local day (review batch Q1: H5.1, H5.2a-e, H5.3, M5b, M9e, M9f, M9j). PR #169.

Changes:
- Series edits (H5.1): the occurrence's wall time goes onto the series' first date in the series' IANA zone. The Outlook path uses the repeat's zone, else the event's start zone, else the mailbox's; the middle tier (personal and channel) uses the form's eventTimeZone. A subject-only summer edit no longer moves the series. A series that starts in a repeated fall-back hour keeps its pass.
- Events zone keys (H5.3): events_tz::key_for_iana maps every IANA zone to a key in Teams' list. Windows names and keys read as zones (key_for_windows, zone_named).
- Calendar and dates (H5.2): desktop/qml/local_date.mjs is used by Theme, CalendarView and MeetingForm. It reads date-only strings as local days, keeps all-day events on their own dates, counts calendar-day columns and wall-clock minutes (including events in a repeated hour), and counts mini-calendar weeks from dates. Personal all-day events now float, as work ones do.
- M5b: the mailbox zone is cached only once it has been read.
- M9e: any RFC 5545 iCalUId is accepted and encoded into Graph's filter.
- M9f: the UTC fallback sends utcOffset 0, and MRI-only invitees make a meeting.
- M9j: the mini calendar follows the view after its arrows are used.
- Harness: --cal-edit takes a scope.

Tests:
- Rust DST cases for Los Angeles, Berlin and Sydney (spring, fall, winter to summer; Outlook and middle tier), plus a skipped time and a repeated hour.
- Zone-key coverage over the whole tzdb; Windows names.
- mt_event, all-day floating, mailbox caching, iCalUId encoding.
- JS cases in six zones.
- CI green at 24fe4845 (69 calendar and events tests on the MacBook box). Codex is clean at the head.

Live check: testpc2 (Los Angeles), OST Test 3. A weekly series from 10/26 10:00 PDT, renamed with an "all events" subject-only edit, kept its 10:00 PST occurrence (18:00Z). The series was then cancelled.

Not verified live: Events zone keys, personal-calendar paths, the channel series edit, and the DST-week grid. These are covered by tests.
<!-- SECTION:FINAL_SUMMARY:END -->
