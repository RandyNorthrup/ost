---
id: TASK-1184
title: 'Calendar: Outlook''s time line in Teams'' words for the repeats not yet read'
status: To Do
assignee: []
created_date: '2026-12-26T03:05:00Z'
updated_date: '2026-12-31T11:05:00Z'
labels:
  - calendar
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1159 put Teams 26334's own time-line words into Outlook's form for the series tl1 read: a relative monthly and yearly one every month or year with one weekday, a numbered one, the fourth Thursday until a day, and a monthly one by date; with cal62b's weekly and yearly-by-date reads. Teams' words for the rest are not read, so OST says its own guess or, where a guess would be false, Teams' repeat-box sentence: every day, every N days, every N weeks on a set of days, weekly on several days, every 2 or more months or years (by date or by the week of the month), and a set of weekdays by the week of the month (cal62c read "Occurs every first ..." with no weekday named).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's Outlook form time line is read (word for word, with its effective day and until) for: every day, every 2 days, every 2 weeks on two days, weekly on two days, every 2 months by date and by the week of the month, every 2 years, and a set of weekdays by the week of the month
- [ ] #2 OST's time line says each of them as read; a QML test per shape is red with OST's present words back
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in Teams 26334's Outlook form on 2026-12-29 (slot s1184, Test 5's own calendar, nobody invited; five series made through Graph, deleted after and read back as gone, no Save pressed). The time line, word for word:
- weekly on two days: "Occurs every Monday and Tuesday from 12:00 PM to 12:30 PM effective Tue 12/29/2026 until Tue 6/22/2027"
- every day: "Occurs every day from 12:00 PM to 12:30 PM effective Fri 1/8/2027 until Thu 4/8/2027"
- every 2 days: "Occurs every other day from 12:00 PM to 12:30 PM effective Fri 1/8/2027 until Thu 4/8/2027"
- every 3 days: "Occurs every 3 days from 12:00 PM to 12:30 PM effective Fri 1/8/2027 until Thu 4/8/2027"
The repeat box says the same without the time: "Occurs every other day until Apr 8, 2027", and "Occurs every other day" beside a suggestion.
- Changing week to day chooses all seven days and moves the end to three months after the start; with an interval above 1 the unit is named "days" and the row of weekdays is gone.
- With two weekdays chosen, moving the Start to a Friday changes neither day, in a new series and in an existing one; only "effective" follows.
Not read yet, so #1 stays open: every 2 weeks on two days, every 2 months by date and by the week of the month, every 2 years, a set of weekdays by the week of the month. Teams' question on closing a changed series is not titled "Discard event"; the runner knew only that one and stopped there.

Read in Teams 26334's Outlook form on 2026-12-31 (slot s1184 again, Test 5's own calendar, nobody invited, nothing saved; every series deleted and read back as gone). The time line, word for word, without its times:
- every 3 weeks: "Occurs every 3 weeks on Friday"; every 2 weeks: "Occurs every other Friday"
- every 2 months by date: "Occurs on day 8 of every other month"; every 3: "Occurs on day 8 of every 3 months"
- every 3 months by the week: "Occurs every 3 months on the second Friday of the month"; every 2: "Occurs every other second Friday"
- every 2 years by date: "Occurs every January 6 from 9:00 AM to 9:30 AM effective Wed 1/6/2027 until Fri 1/31/2031"; by the week: "Occurs every year on the first Thursday of January". Teams' form drops the two years: it has no interval for years, and its sentence is false for such a series.
- 12 times (Tuesdays): "Occurs every Tuesday ... effective Tue 1/5/2027 until Tue 3/23/2027"; the repeat box says "Occurs every Tuesday. Choose an end date."
The repeat box says the same words with "until Apr 8, 2027".

Read in Outlook's public scripts (the ones Teams' form loads), which name every sentence: daily 1, 2 and N ("every day", "every other day", "every {0} days"); weekly 1, 2 and N ("every {0}", "every other {0}", "every {1} weeks on {0}"); monthly by date 1, 2 and N; monthly by the week 1, 2 and N; yearly by date and by the week, without an interval. Several weekdays are joined as "A and B" or "A, B, and C", from the week's first day on, so every 2 weeks on two days is "Occurs every other Monday and Tuesday" (from the code, not seen on the screen). By the week of the month the weekday is one name, "day", "weekday" or "weekend day"; for any other set there is no name, which is why the first reading showed "Occurs every first from ...".
<!-- SECTION:NOTES:END -->
