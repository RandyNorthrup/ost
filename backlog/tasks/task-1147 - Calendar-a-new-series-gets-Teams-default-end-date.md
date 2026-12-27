---
id: TASK-1147
title: 'Calendar: a new series gets Teams'' default end date'
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T12:25:00Z'
updated_date: '2026-12-27T03:25:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 gives a new series an end date unless somebody removes it; OST sends a new series with no end. So today OST quietly makes endless series where Teams makes ones that end (T1, 2026-12-25: Teams' daily from Dec 31 ended 2027-03-31, its weekly with the Start picked on Fri Jan 1 ended 2027-06-18; OST's same two had no end). Earlier points: daily Dec 23 -> Mar 23 (cal54), weekly Dec 22 -> Jun 15 (cal53), and one weekly from cal54 with no end. Those points are the check, not the rule: they don't make one rule by themselves, so the rule comes from Teams' own code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 From Teams 26334's own code (its calendar bundle), how the default end is worked out for every pattern: daily, every weekday, weekly, monthly, yearly and a custom interval; counted from which day (the picked Start or the first occurrence; T1's weekly says the picked Start); and what happens to it when the Start or the pattern changes before saving. Recorded with the file and function names, and checked against the measured points (Dec 31 -> Mar 31 daily, Jan 1 -> Jun 18 weekly, cal53, cal54)
- [x] #2 OST's new series gets that end date for every pattern, worked out the same way, and follows a change of Start or pattern before saving as Teams' form does
- [x] #3 The form shows it as Teams does: the sentence ("Occurs every day until Mar 31, 2027") and the Until field; "No end date" (Remove end date) stays choosable and then nothing ends
- [x] #4 An existing series with no end stays without one when it is edited (T1 leg C: Teams kept noEnd when the Start date moved)
- [x] #5 Tested with red drills for the rule per pattern, for following a Start change, and for an endless series kept endless; checked live against Teams on one daily and one weekly series
- [x] #6 The changelog line tells people that OST no longer makes endless series where Teams makes ones that end
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' rule, from its own code (calendar agent, 2026-12-25). Teams 26334's New event on your own calendar is Outlook's hosted calendar form (outlook.office.com/hosted/calendar), so the code is Outlook's, not in the Teams package. Read from the 576 Outlook script URLs cached in Teams' WebView2 cache on testpc2 (read-only, 13:09–13:12 UTC; public CDN res.public.onecdn.static.microsoft/owamail/hashed-v1/scripts/), copied to ~/.cache/ost-agents/calendar/t1147/owajs. Module numbers are of owa.52926.h.72ca5739.js unless said:
- Default end (module 804450, from the repeat unit picked and the event's Start date then): Daily: Start + 3 calendar months (owa.HostedCalendarBoot 891956 addMonths, clamped to the month's last day: Nov 30 -> Feb 28). Weekly and Custom (Custom counts as weekly): Start + 25 weeks. Monthly (by date, day of Start): Start + 12 months. Yearly: no end. The interval is kept and does not scale the end. Outlook has no "every weekday" unit: Mon-Fri is weekly's day toggles.
- Picking a unit in the time panel (RecurrenceInterval, 811003; the quick list 502326 the same unless it's the series' own unit, then the series stays): the rule is made anew from Start (weekly: Start's weekday; monthly: Start's day) with that unit's end; an Until set by hand is replaced.
- Interval (811003), weekday toggles (56585's handler, 3848) and the monthly/yearly "On day / On the fourth Thursday" choice (841270, 230843 reads the end): the end stays.
- Start date moved (e5): the pattern is rebased on the new Start (monthly day, relative place, yearly month/day; a weekly with ONE day takes the new Start's weekday, that part is TASK-1015 #7's); Until stays unless the new Start is after it, then Until = new Start + the old (Until - range start) in days (891956 ex: days, not ms). No end stays no end.
- Until picked (9397): a day before Start is ignored; "Remove end date" -> NoEndRecurrence.
- What it shows: with an end "Until [Mar 31, 2027 v] [bin]", the date button named "Occurs every day until Mar 31, 2027"; without, a brand link "Choose an end date" in Until's place, named "Occurs every Thursday. Choose an end date." (T1 a_form/b_form/c_form/d2_form.ui).
- Teams' own forms give no end: its scheduling form's repeat list (calv2-sf-recurrence, 374080-508137894a117bcb.js onChangeProcessing: Every weekday/Daily/Weekly/Monthly/Yearly) sends endDate undefined; its Custom dialog starts on "Never". Not yet checked on the box: whether a channel meeting opens that form or Outlook's (until then OST gives a channel meeting no end).
Checks against the measured points (base day = Start when the unit was picked): T1 A daily Dec 31 -> Mar 31; T1 B Series turned on Fri Dec 25 (weekly, until Jun 18 = Dec 25 + 25 weeks), Start then moved to Jan 1 and Until kept; cal53 weekly Dec 22 -> Jun 15 (+25 weeks); cal54 daily Dec 23 -> Mar 23 (+3 months). cal54's one weekly with no end: an existing series (leg C kept noEnd).
OST (branch task-1147-default-end on the TASK-1098 trial head): series_start.mjs defaultEnd/addMonths/afterUnit, preset/defaultSeries with ends, afterMove keeps the span in days; MeetingForm defaultEnds (not channel, channel form, personal account or team calendar), pickUnit, Set recurrence's unit, the Until link and names; the fields card above the cards after it while the time panel is open (the panel's repeat row was under the body card: a Series on a one-off event couldn't reach Until or Remove). Found, not fixed here: with the options pane open the panel is 659 wide and Remove end date (at 672) is outside it.

Built so far (#1025): on main 641d476af, PR #1025 at 3a1de0f6c.
- #2: a new series gets Outlook's end from its Start date: daily three months (clamped), weekly and Custom 25 weeks, monthly twelve months, yearly none. A new unit starts the repeat again with that unit's end. Interval, weekdays and the day choice keep the end. A Start moved past Until keeps its distance in days.
  - node, series_start.test.mjs: "a new repeat's default end, per unit, as Outlook's form works it out", "the repeat list's choices end as Outlook's form ends them, from the Start date", "a new unit starts the repeat anew from the Start date with that unit's end", "a Start moved past Until keeps its distance in days, across a clock change too".
  - QML, tst_calendar_default_end: test_a_new_daily_meeting_ends_three_months_on, test_series_on_an_event_ends_25_weeks_on_and_shows_it.
  - A channel meeting gets no end (test_a_channel_meeting_gets_no_end), as Teams' own New meeting window sends none.
- #3: the end shows before saving. With an end, Until's date field is named "<repeat> until <date>" (Teams' "Occurs every day until Mar 31, 2027" for every 1; the summary's words for other counts). Without one, the link "Choose an end date" shows. Remove end date (and Remove in Set recurrence) stays and then nothing ends. Both are reachable from the keyboard.
  - tst_calendar_default_end: test_series_on_an_event_ends_25_weeks_on_and_shows_it, test_the_end_opens_from_the_keyboard.
  - tst_calendar_repeat_row: test_the_row_and_the_time_line_name_a_count_other_than_one.
- #4: an endless series stays endless when edited, except for a new unit (test_an_endless_series_stays_endless_but_for_a_new_unit).
- #6: changelog.d/TASK-1147.changed.md says a new repeating meeting now ends by default as in Teams, and how to make one without an end.
- Red drills, each failing the test it should:
  - 6 in node;
  - 13 in QML: a channel meeting given an end, the Set recurrence unit keeping its end, the repeat list giving no end, no "Choose an end date" link, the panel under the body, Series giving no end, a new unit keeping the end, Until's old name, and the end without its Tab stop, Enter, Space or outline;
  - the proven words with both fallbacks removed: four tests red.
- Runs at 3a1de0f6c's tree: harness tests 5830 run, 0 failed (run 51902887700); all 140 QML test files passed (run 51902917717).
Still open: #5's live part, one daily and one weekly series made in Teams and in OST on the same days, their ends read back through Graph. Booked as s1147 for 2026-12-26 14:10 UTC. The red drills of #5 are done (above).

Live part of #5, done (calendar agent, 2026-12-27 03:05-03:19 UTC, Teams 26334, OST built from f2465509c, test account, Pacific). Three legs, each made once in Teams' form and once in OST's form on the same days, both series read back through Graph:
- Daily from Thu Jan 7, 10:00: the same in every field compared (pattern, interval, range, startDate, endDate, zone, start). Ends 2027-04-07 in both; Teams' form said "Occurs every day until Apr 7, 2027".
- Daily with the Start then moved to Thu Jan 14: the same in every field, ends 2027-04-07 in both.
- Weekly with the Start picked on Fri Jan 8, 11:00: ends 2027-06-19 in both (Teams: "Occurs every Friday until Jun 19, 2027").
So #5's live part is proven on one daily and one weekly series. The weekly leg also showed a difference outside this task's end date: with the weekday left at its default (the old Start's Saturday), Teams moved the day to Friday with the Start date, and OST kept Saturday (its series began Sat Jan 9). That is its own task, not this one's end date. All test events were deleted and read back as gone.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new series in OST now gets Teams 26334's default end date for every pattern, worked out as Teams' own code does, follows a Start or pattern change before saving, and keeps an endless series endless when it is edited. Checked by red drills and live against Teams on one daily and one weekly series (same end dates read back through Graph).
<!-- SECTION:FINAL_SUMMARY:END -->
