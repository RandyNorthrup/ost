---
id: TASK-1260
title: >-
  Calendar: a new weekly series' default weekday follows the Start date as in
  Teams
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-27T03:25:00Z'
updated_date: '2026-12-31T11:59:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured live on 2026-12-27 (Teams 26334, test account, Pacific): a new weekly series with its weekday left at the default (the old Start's Saturday), then the Start date moved to Fri Jan 8. Teams moved the day with it ("Occurs every Friday until Jun 19, 2027"; the series starts Fri Jan 8). OST kept Saturday, so its series began on Sat Jan 9: a day later, on another weekday than the one the person picked as Start. TASK-1015's weekly leg is a different case: Wednesday was picked by hand and the Start put on a Friday, and Teams kept Wednesday. So Teams seems to move the day only while it is the untouched default. That is a guess from two points; it is measured first, and nothing changes in OST until it is.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Measured in Teams 26334's form, each case with what Teams sends or what Graph reads back, and from Teams' own code where it shows the rule: (a) the default weekday untouched and the Start date moved; (b) a weekday picked by hand and the Start moved; (c) the default day touched and set back to the same day, then the Start moved (does it count as picked or as default?); (d) several weekdays chosen and the Start moved; (e) a monthly series ("day 9") when the Start moves to another day. Recorded in the notes before anything changes in OST
- [x] #2 OST's new series does what #1 measured in each case, and OST changes nothing in this behaviour before #1 is recorded
- [x] #3 Red drills for each case of #2, each failing the test it should
- [ ] #4 Checked live against Teams on one weekly series with the default day and the Start moved, both read back through Graph
- [x] #5 The changelog line tells people that a new weekly series' day now follows the Start date as in Teams
- [ ] #6 An existing weekly series with one weekday follows a moved Start as Teams' form does; what Teams sends for it is measured first, then OST does the same, with tests
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1 measured on 2026-12-28 09:12-09:21 UTC (slot s1260: Teams 26334's own form on testpc2, OST Test 5, nobody invited, every event deleted again). Each case: New event, Series, the Start date moved with the picker, Save, the series read back through Graph. Opened on Mon Dec 28, so every one began as "Occurs every Monday until Jun 21, 2027".
- (a) The day untouched: Start to Fri Jan 8 gives Friday, then to Thu Jan 14 gives Thursday. Graph: weekly on Thursday from Jan 14.
- (b) Tuesday picked and Monday taken off, Start to Fri Jan 8: Friday. Graph: weekly on Friday from Jan 8.
- (c) A click on Monday, the only day, leaves it on. Taken off by way of Tuesday and set back, Start to Fri Jan 8: Friday. Graph: weekly on Friday from Jan 8.
- (d) Monday, Tuesday and Wednesday, Start to Fri Jan 8: the three stay. Graph: Monday, Tuesday, Wednesday, the first on Mon Jan 11.
- (e) Monthly, "On day 28" chosen by itself (also offered: "On the fourth Monday", "On the last Monday"), Start to Fri Jan 8: "On day 8", with "On the second Friday" as the other choice (seen, not picked). Graph: day 8 from Jan 8, until Dec 28, 2027.
So: one weekday goes with the Start date, whoever chose it; several stay. The end date stays as it was when the series was made, as OST has it already.

The description's guess (only the untouched default moves) is wrong, and so is what it says of TASK-1015's weekly case: there the Start date was moved to the Friday first and Wednesday picked after it (log of 2026-12-25, 11:57:25 and 11:57:37 UTC), so no Start moved after the pick.

Read on 2026-12-29 (slot s1184, the form only, nothing saved): with exactly two weekdays chosen, moving the Start to a Friday changes neither, in a new series (Monday and Tuesday) and in an existing one (Monday and Wednesday); only "effective" follows. OST keeps both too.

Not measured: a series that was there before with one weekday, edited to a Start on another weekday (the same slot didn't reach it); a channel meeting's form; the rule in Teams' own code (the page named no script addresses). OST does there what it did before.

Built on 2026-12-28 (the PR follows). A new weekly series with one weekday now takes the Start date's weekday, whoever chose the day; several weekdays stay. The rule is daysAfterMove in series_start.mjs, used by MeetingForm.qml when Start moves. A series that was there before and a channel meeting's repeat are left as they were: neither was measured. Monthly "On day N" followed Start already and has a test of its own now.
Tests: tst_calendar_series_weekday.qml has one test for each measured case, with the rule as it is sent, and one for each thing that stays; series_start.test.mjs has the rule by itself. The 31 test files the change touches pass on Qt 6.10 and 6.11. Seven deliberate breaks, each with its prediction written first, failed exactly the tests named for them: the rule off, several days following, only the untouched day following, an existing series following, a channel meeting following, the moved series keeping its old day of the month, the only weekday clicked off.
Still open: #4, OST's form live beside Teams.

Built so far (#1648): #1, #2, #3 and #5. Open: #4, OST's form live beside Teams, and #6.

For #6, read on 2026-12-31 (slot s1184, the form only, nothing saved): a series that was there before, weekly on Monday, with its Start moved to Friday Jan 8 becomes "Occurs every Friday"; the end stays. So an existing series with one weekday follows its Start too, as a new one does. OST leaves an existing series' weekday as it was. What Teams sends isn't measured.
<!-- SECTION:NOTES:END -->
