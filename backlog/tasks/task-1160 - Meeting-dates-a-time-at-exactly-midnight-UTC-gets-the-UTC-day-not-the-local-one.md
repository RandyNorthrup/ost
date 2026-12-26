---
id: TASK-1160
title: >-
  Meeting dates: a time at exactly midnight UTC gets the UTC day, not the local
  one
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-25T15:04:00Z'
updated_date: '2026-12-25T22:32:00Z'
labels:
  - meetings
  - dates
  - qml
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt.formatDate(<JS Date>, fmt) formats the UTC day when the time is exactly 00:00:00 UTC, and the local day otherwise (measured with Qt 6.11.2, TZ=America/Los_Angeles, 2027-01-03T00:00:00Z: Qt.formatDate gives 2027-01-03; formatDateTime, toLocaleDateString and getDate give 2027-01-02; one second later all agree). So west of UTC a meeting at 4:00 PM Pacific in winter (5:00 PM in summer) is shown under the next day: the channel Meetings pane names the wrong weekday ("Thursday 4:00 PM" for a Wednesday meeting) and can put it under the next month, and a recap row shows the next month. Present in every release so far, as old as the pane. Places on main 3ac639641: ChannelMeetingsPane.qml:121 (month heading), :166 (weekday in the time text), :233 (custom range label), :485 (month in the date tile, beside a right getDate()), MeetingRecapsView.qml:992.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every date the channel Meetings pane and Meeting recaps show is the local day, also for a time at exactly 00:00:00 UTC (theme.fmtDate in all five places)
- [x] #2 The QML lint refuses Qt.formatDate( in desktop/qml, saying why and what to use instead, with a test of its own; no baseline (none left)
- [x] #3 A QML test at 00:00:00 UTC that names the weekday runs in a zone west of UTC from its own file, so it fails in CI (UTC) without the fix; the drill (Qt.formatDate put back) is red
- [x] #4 Other ways into the same trap (a JS Date handed to a date-typed property or to a QDate argument) listed in the notes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. theme.fmtDate in the five places.
2. tools/lint/qml_format_date.py with its tests, in lint.sh qml.
3. qml-tests.sh: a // qml-test-tz: line sets the file's TZ; the pane's test in Pacific time.
4. Drills with the runner in UTC; other routes into the trap listed.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (task-1160-local-dates, ff9f44f40, not pushed yet): all five places on theme.fmtDate; the lint (0 left, 5 on main); qml-tests.sh reads // qml-test-tz:; tst_meeting_dates_local_day.qml in PST8PDT. Drills, runner forced to TZ=UTC as CI, by drill-verdict: BASE OK; Qt.formatDate back at :166, :121, :485 each RED on its own test; tz line removed and runner without TZ RED (zone test).
Other routes (AC #4): no QDate in desktop/src or the Rust bridges; `property date` is a QDateTime and keeps a 00:00:00Z time and its local day (measured); Qt.formatDateTime/formatTime, Qt.locale().toString and toLocaleDateString give the local day; the reverse, Date.fromLocaleDateString, returns UTC midnight (the day before west of UTC) and is used nowhere in desktop/qml.

PR #993 (742325edf on 32b6a194c): QML lint green on GitHub (ghbuild qmllint, 16:59 UTC), pushed 16:59, @codex review asked. Lint also refuses Date.fromLocaleDateString (coordinator); changelog wording by the coordinator.

meetx, 2026-12-25 (#4): other ways into the same trap, read in Qt 6.10/6.11's QML engine. (a) Qt.formatDate(jsDate): the JS Date becomes a QDate through its UTC date, so a time at 00:00:00Z gives the day before west of UTC; it is fixed in all five places and the lint refuses it. (b) Date.fromLocaleDateString(...) returns UTC midnight, so a QDate made from it or Qt.formatDate on it gives the UTC day; the lint refuses it too. (c) A JS Date passed to a C++ QDate argument (an invokable taking QDate) converts the same way as (a). None are in desktop/qml today. A new one would go through an invokable's signature, which the lint can't see. (d) Not affected: a 'property date' holds a QDateTime (local), and Qt.formatDateTime, Qt.formatTime, Qt.locale().toString and toLocaleDateString all give the local day. Tests run without tzdata via a POSIX TZ rule (PST8PDT,M3.2.0,M11.1.0).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Dates in the channel Meetings pane and Meeting recaps now show the local day, also for a time at exactly 00:00:00 UTC; before this they showed the UTC day west of UTC.

Changes:
- ChannelMeetingsPane.qml (4 places) and MeetingRecapsView.qml (1) use theme.fmtDate instead of Qt.formatDate.
- tools/lint/qml_format_date.py (with its tests) refuses Qt.formatDate( and Date.fromLocaleDateString( in QML/JS, skipping comments and strings; run from lint.sh.
- tools/ci/qml-tests.sh: a '// qml-test-tz: <TZ>' line sets TZ for its own file (docs/testing/qml-tests.md).
- desktop/tests/tst_meeting_dates_local_day.qml runs in PST8PDT: weekday text, month heading, day tiles and a custom range at 00:00:00Z.

Tests: the lint tests; the QML test, red with Qt.formatDate put back (5 drills RED); qmllint. PR #993, merged as 8a8543619.
<!-- SECTION:FINAL_SUMMARY:END -->
