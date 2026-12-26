---
id: TASK-1133
title: 'A new yearly series goes in Teams'' shape: no count with year'
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T04:17:00Z'
updated_date: '2026-12-26T00:24:00Z'
labels:
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST sends a new event's yearly repeat as patternType 5 yearly {interval, month, dayOfMonth}. Teams 26334's middle-tier builder (its bundle) sends yearly {month, dayOfTheMonth} with no interval, and relativeYearly {month, dayOfTheWeek, dayOfTheWeekIndex}, and Teams' own event page sent AbsoluteYearly without Interval (calrel1 y_net.txt). The form has no count with year since TASK-1096; what the middle tier makes of OST's extra interval, and of dayOfMonth beside Teams' dayOfTheMonth, is not measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A measured create (test account, deleted after, gone on Graph's word) shows how the middle tier reads OST's yearly pattern: Graph's pattern, interval, month, day and the first two occurrences
- [ ] #2 A new yearly series is sent in the shape Teams sends, or the measurement shows OST's shape gives the same series, with the capture named in the notes
- [ ] #3 A test holds the sent shape
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1004): a new yearly repeat goes to the middle tier in Teams' shape, {patternType 5, yearly: {dayOfTheMonth, month}}, and a new relative yearly one without its count (mt_new_pattern in mt_event_in); every few years is refused before anything is sent; test a_new_yearly_repeat_goes_as_teams_form_builds_it with a red drill on the old shape. Open: AC #1, the live create and read-back.

2026-12-26 (calendar agent), y1133 (00:15–00:23 UTC, linuxlt, OST Test 4's own calendar, a harness build of task-1133-yearly-shape at b7382da4b, sha256 9a43af5f…b27): three new series made through OST's form and the middle tier, read back through Graph (OST's detail op) and its calendar view, cancelled as series and gone on the server's word (each master's read "This isn't available"; five windows read back none):
- y1 yearly December 24: made (schedule err none); Graph absoluteYearly interval 1, month 12, dayOfMonth 24, range noEnd from 2026-12-24; first two 2026-12-24, 2027-12-24.
- y2 yearly February 29, 2028: made; Graph absoluteYearly interval 1, month 2, dayOfMonth 29, from 2028-02-29; occurrences 2028-02-29 and 2029-02-28 (a common year's falls on February 28).
- m1 monthly day 24 (the control): made; absoluteMonthly interval 1, dayOfMonth 24; first two 2026-12-24, 2027-01-24.
AC #1: measured.
<!-- SECTION:NOTES:END -->
