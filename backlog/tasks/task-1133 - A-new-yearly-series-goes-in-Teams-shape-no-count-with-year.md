---
id: TASK-1133
title: 'A new yearly series goes in Teams'' shape: no count with year'
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T04:17:00Z'
updated_date: '2026-12-26T09:10:00Z'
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
- [x] #2 A new yearly series is sent in the shape Teams sends, or the measurement shows OST's shape gives the same series, with the capture named in the notes
- [x] #3 A test holds the sent shape
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' bundle for its yearly, relative yearly and monthly shapes.
2. Convert a new yearly repeat to that shape where every middle-tier write is built (mt_event_in); refuse every few years before sending; leave a kept series and the Outlook writer as they are.
3. A request-level test with a red drill on the old shape; then a live create, read-back and delete on a test account.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 (calendar agent):
- rel2 y1 (22:12:48 UTC, testpc1, Test 1's own calendar, a new meeting through the middle tier): OST's yearly {interval, month, dayOfMonth} on Dec 24 was refused: schedule 400 ErrorInvalidRequest "Failed to execute Office365 backend request CreateEventRequest_User …"; nothing was made (0 series masters read). In the same run relativeYearly {month, dayOfTheWeek, dayOfTheWeekIndex} was made and read back as expected.
- Teams' shape, from its bundle (374080.js, read 2026-12-25): yearly by date {patternType Yearly, yearly: {dayOfTheMonth, month}}, no interval (the Set recurrence builder and the Yearly preset, {dayOfTheMonth: getDate(), month: getMonth()+1}); relativeYearly {month, dayOfTheWeek, dayOfTheWeekIndex}, no interval; monthly by date {dayOfMonth, interval}, as OST sends it.
- AC #2: mt_new_pattern, in mt_event_in (every middle-tier write: a new personal, online or channel meeting, a personal update, a team update with a new rule), sends a new yearly repeat as {patternType 5, yearly: {dayOfTheMonth, month}} and a new relative yearly without its count; every few years is refused before anything is sent (YEARLY_COUNT_REFUSED). A kept series' pattern and the Outlook writer are unchanged.
- AC #3: a_new_yearly_repeat_goes_as_teams_form_builds_it. Mac mini at b7382da4b: api::calendar 192 passed, the test 1 passed; clippy workspace exit 0, desktop exit 0; drill old-shape (the form's pattern sent as it is): "BASE OK: 1 ran, 0 failed", "RED: api::calendar::tests::a_new_yearly_repeat_goes_as_teams_form_builds_it (1 of 1)" (left yearly {dayOfMonth 24, interval 1, month 12}, right {dayOfTheMonth 24, month 12}).
- AC #1 stays open: the live create and read-back of the new shape.

2026-12-26 (calendar agent), Codex's thread on #1004 (an edit that leaves a yearly repeat alone was converted, or refused every 2 years): an update converts a new yearly repeat to Teams' shape (mt_update_event, the personal update, update_meeting and a team update) and refuses one every few years only where the rule is new (recurrenceChanged); a rule kept as read, or left alone every few years, goes as it was, and a title-only edit goes. A new meeting (mt_event) converts and refuses as before.
- Test: a_yearly_repeat_is_converted_only_where_the_rule_is_new (the title alone, personal and team; a new rule refused; left alone every year converted, every 2 years as it was; a create). GitHub harness-tests at the fix's tree (6109a2a86, run 51870510321): api::calendar 193 passed, `drill-verdict --base`: "BASE OK: 193 ran, 0 failed"; clippy (run 51875459333, workspace and desktop -D warnings): both "Finished", exit 0.
- Drills (drill-verdict, each its own run): old-shape and rel-yearly-keeps-count "RED: api::calendar::tests::a_new_yearly_repeat_goes_as_teams_form_builds_it"; kept-alone (refused wherever the rule isn't kept) RED at row 1, the title alone (calendar.rs:9641); changed-alone (refused only where the rule changed, a create too) RED at row 3, a create every 2 years (9702); unchanged-not-converted (an update left alone not converted) RED at row 4 (9680): each "RED: api::calendar::tests::a_yearly_repeat_is_converted_only_where_the_rule_is_new".

Built so far (#1004): a new yearly repeat goes to the middle tier in Teams' shape, {patternType 5, yearly: {dayOfTheMonth, month}}, and a new relative yearly one without its count (mt_new_pattern in mt_event_in); every few years is refused before anything is sent; test a_new_yearly_repeat_goes_as_teams_form_builds_it with a red drill on the old shape. Open: AC #1, the live create and read-back.

2026-12-26 (calendar agent), y1133 (00:15–00:23 UTC, linuxlt, OST Test 4's own calendar, a harness build of task-1133-yearly-shape at b7382da4b, sha256 9a43af5f…b27): three new series made through OST's form and the middle tier, read back through Graph (OST's detail op) and its calendar view, cancelled as series and gone on the server's word (each master's read "This isn't available"; five windows read back none):
- y1 yearly December 24: made (schedule err none); Graph absoluteYearly interval 1, month 12, dayOfMonth 24, range noEnd from 2026-12-24; first two 2026-12-24, 2027-12-24.
- y2 yearly February 29, 2028: made; Graph absoluteYearly interval 1, month 2, dayOfMonth 29, from 2028-02-29; occurrences 2028-02-29 and 2029-02-28 (a common year's falls on February 28).
- m1 monthly day 24 (the control): made; absoluteMonthly interval 1, dayOfMonth 24; first two 2026-12-24, 2027-01-24.
AC #1: measured.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new yearly series goes to the middle tier in Teams' own shape, {patternType 5, yearly: {dayOfTheMonth, month}}, and a new relative yearly one without its count (mt_new_pattern in mt_event_in, #1004). Every few years is refused before sending, and an edit that leaves the repeat alone keeps it as it was. Tested at the request level with red drills. y1133 measured the live create and read-back on a test account (December 24 and February 29 as Teams makes them), all deleted.
<!-- SECTION:FINAL_SUMMARY:END -->
