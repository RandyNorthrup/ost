---
id: TASK-1121
title: >-
  Events in British Columbia's and Alberta's new Windows zones: OST reads the
  zone, never falls back silently
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T21:57:00Z'
updated_date: '2026-12-27T20:18:00Z'
labels:
  - bug
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
zone_named() (src/api/events_tz.rs) asks only Teams' list (key_for_windows) and IANA, never WINDOWS_IDS / windows_zone(). So an event carrying "British Columbia Standard Time" or "Alberta Standard Time" (the new Windows ids; testpc1's tzutil /l lists both, 2026-12-24) reads as None, the same in 0.6.0, 0.6.5 (0f3c9c208) and main. Then a series' time of day is read in recurrenceTimeZone, else originalStartTimeZone, else the mailbox zone, else the system zone (calendar.rs ~5300), and form_zone falls back to the system zone, silently: a Vancouver series seen from Los Angeles shows and can send its times an hour off from March 14, 2027. A second hard-coded map, search::windows_zone (search.rs:141), sends America/Vancouver as "Pacific Standard Time" and America/Edmonton as "Mountain Standard Time" (attendance.rs:149 timeZoneId, {WINTZ} in search.rs:266). Run time: jiff reads the system's tzdata on Linux (bundled jiff-tzdb 2026f only on Windows/wasm); the AppImage brings no zoneinfo (host's); the Flatpak sees org.kde.Platform 6.11's. Found by reading the code (coordinator's question on TASK-1011, 2026-12-24); nothing built or run yet. Hotfix material for criteria 1 and 2 (they can move somebody's series); held for the tz4 result (TASK-1011 zone bug), then one bug-fix release on 0.6.5 and main. Not a 0.6.5 blocker.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 zone_named reads every id in WINDOWS_IDS: "British Columbia Standard Time" is America/Vancouver and "Alberta Standard Time" America/Edmonton, offsets checked in January and July 2027; one test over ALL ids: whatever windows_zone knows, zone_named knows too (red drill: the test fails on today's zone_named)
- [x] #2 A series whose own zone name is unknown never gets times worked out in another zone: a change to its times is refused in words (as KEPT_REPEAT_REFUSED) or its times are left out of what is sent; changes that don't touch the times keep working (red drill)
- [x] #3 search.rs:141's hard-coded map is gone; attendance.rs and {WINTZ} take events_tz's Windows id; if Microsoft's report service refuses the new names, the notes say so and the id it accepts is used
- [ ] #4 Run-time data recorded: which tzdata the KDE 6.11 runtime carries, and whether Qt's local time (JS Date, isoLocal) in the AppImage and the Flatpak uses system files or ICU 73's built-in data; if JS Date and jiff can disagree on one machine for these zones, that is fixed first
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One list of Windows zones (events_tz): zone_named reads every Windows id and Teams-like key, an unknown name is logged once; search and attendance take events_tz's Windows id (#1, #3).
2. A series whose own zone is unknown keeps its times: a changed time is refused in words, other changes go (Outlook, personal, channel) (#2).
3. Tests and red drills in a cloud run (cloud-order/1121); #4 read on linuxlt's runtime.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Rebased onto main 41c04ae86 on 2026-12-27 (two commits). Solved by hand in calendar.rs: update_team_meeting's series event is `series_own` now; main's `own` (the people the form doesn't hold) had shadowed it without a conflict, and a channel series would have had the people copied over its times. The two test modules at the file's end are both kept.

#4, read by the ci agent on linuxlt at 2026-12-26 23:34 UTC, read only, from the runtime's files, no app started:
- Only org.kde.Platform//6.11 is installed (system, commit 2c059c88, 2026-11-17).
- Its share/zoneinfo/tzdata.zi says "# version unknown" but has the change: with TZ set to the runtime's own zone files, America/Vancouver is -0700 in January and July 2027, America/Edmonton -0600 in both.
- Its zone lines match the host's tzdata 2026f line for line (Vancouver "-8 C PDT 2026 N 1 2" then "-7 - MST"; Edmonton "-7 C M%sT 2026 Jun 18", "-7 C MDT 2026 N 1 2", "-6 - CST"), so its content is at least 2026c.
- Not measured yet: whether Qt's local time (JS Date, isoLocal) in the AppImage and the Flatpak reads the system's zone files or ICU 73's built-in data, and whether JS Date and jiff can disagree on one machine. That needs one print of new Date(2027, 0, 15).getTimezoneOffset() with TZ=America/Edmonton in each package beside jiff's answer, on a booked box. #4 stays open until then.

Cloud run 1121 (2026-12-27 14:49-16:04 UTC, the three commits on main 41c04ae86, Rust 1.93.1): check, clippy with and without the harness, and the test set of CI green (teams-cli 1400, ost-vfx 156, ost-desktop 4859 and 10). Red drills, each red where written before the run and nowhere else: zone_named by exact Windows ids only (new_zones_by_key_and_unknown_ones_in_the_log); an unknown zone's changed series time not refused, for Outlook (three tests of calendar_unknown_zone_tests) and for a personal account and a channel (two); the Meetings search with Pacific for Vancouver (the_meetings_tab_asks_in_a_zone_that_keeps_british_columbias_time).

#3: the ids sent for Vancouver and Edmonton come from the list Teams itself uses, so they are names the services already know; the two new Windows names are read, never sent for an IANA zone.

Rebased onto main 761bd0da8 on 2026-12-27, after #1162 (TASK-1039). Its count of the meetings left for "this and all following events" took the series' zone with a fallback of its own to the system's zone, in the save and in the form's words. Solved by hand in calendar.rs: one function, series_zone, gives the zone for a series' times, for that count and for the words; a name nothing knows gives none. The day of the split is then counted from the series' first meeting (split_from_first: whole days between the two starts, on range.startDate), so the save still works; the form has no first meeting, so it names no number and no last day. An all-day occurrence is told by its date in any zone, as before.

Runs for this rebase (GitHub, 2026-12-27 17:41 UTC, on main 761bd0da8): clippy green. Red drills, each red where written before the run and nowhere else: series_zone falling back to another zone (six tests: three of calendar_unknown_zone_tests, a_split_in_a_zone_ost_doesnt_know_counts_from_the_first_meeting, and the desktop's two of the count); three faults in one run, one test each: the last day kept when the number can't be told (this_and_following_says_how_many_meetings_are_left), the first meeting not handed to the save (this_and_following_in_a_zone_ost_doesnt_know_sends_11_meetings), whole days without rounding (a_split_from_the_first_meeting_rounds_a_clock_change).

Codex on #1179 (2026-12-27), both held, fixed in one commit:
- The first meeting was taken to be on range.startDate. Graph's range can start before it ("The first occurrence of the meeting may be this date or later"; a series' own start is its first instance's, MS-OXOCAL PidLidAppointmentStartWhole). A Monday and Tuesday series with its range from Sunday January 3 split a day early and kept 10 meetings instead of 9. The day is the repeat's first one now (first_day), and the save is refused where that is more than a day from the first meeting's date in UTC.
- Edit series of a channel meeting from a later occurrence: the desktop put the series' own start in place of the occurrence's before the engine compared the form's times with it, so even a new title was refused. The page sends the occurrence's end beside its start, and both go on apart from the series' start (TeamEventRef.opened_start, opened_end). The update is calendar_logic::update_channel_meeting now, outside the Qt glue. The personal and Outlook paths read the opened event themselves and never had this.
Runs (GitHub, 2026-12-27 18:43-19:19 UTC): clippy green, the 320 calendar tests green. Red drills, each red where written before the run and nowhere else: the range's start date as the first meeting's day (a_range_that_starts_before_the_first_meeting_counts_from_the_meeting, the_first_meetings_day_is_the_repeats_first); the series' start handed on as the opened one (a_new_title_from_a_later_occurrence_keeps_the_series_times, while the engine's own channel test stayed green); the page not sending the occurrence's end (test_edit_series_sends_the_opened_occurrences_times in tst_calendar_kept_words, green on Qt 6.10 and 6.11 without the fault).

Built so far (#1179): #1 to #3, that is one list of Windows zones, a series in a zone OST doesn't know keeping its times on every path, and the search and the attendance report taking their zone from that list. Open: #4, whether Qt's local time in the AppImage and the Flatpak reads the system's zone files or built-in data; it isn't measured yet.
<!-- SECTION:NOTES:END -->
