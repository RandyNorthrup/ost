---
id: TASK-1098
title: >-
  New event's repeat offers Teams' day-of-month choices (On December 24 / On the
  fourth Thursday / On the last Thursday) for month and year
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T12:16:00Z'
updated_date: '2026-12-26T09:58:00Z'
labels:
  - desktop
  - calendar
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST keeps a relative series ('the fourth Thursday') when it is edited (0.6.5, TASK-1065) but offers no way to set one. Teams 26334's New event panel does, for month and for year (calrel1 2026-12-24, testpc1/test1, y_form.png: 'On December 24 / On the fourth Thursday of December / On the last Thursday of December'). TASK-1015 #5 lists the panel without these choices and 0094922f9 has no code for them. For main after 0.6.5's merge-back and PR 2 of TASK-1015; one PR with TASK-1096 (the number behind year), the same panel. It also lets people repair inside OST a series an older version rewrote as 'day 24'. (Corrected 2026-12-26: the 0.6.5 changelog never pointed to Teams or Outlook for that; the changelog is to say how such a series is put right.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The choices exactly as Teams words them, for month and year, following the Start date: when 'fourth' and 'last' are both offered, and what a fifth Thursday shows
- [ ] #2 What Teams sends for each on your own calendar (OWA RelativeMonthly/RelativeYearly, AbsoluteMonthly/AbsoluteYearly) and on a team's or shared one (Graph/middle tier), from cal54/calrel captures where they have it, the rest in one short read in a slot already held; OST sends the same
- [x] #3 An existing series opened: the matching choice is preselected; changing nothing sends no Recurrence
- [x] #4 Tests at the request level and in QML, with red drills; the changelog says how a series that an older OST rewrote as 'day 24' is put right
- [ ] #5 A series whose relative pattern names more than one day (Outlook's 'first weekday of the month'; 'the first Monday and Wednesday'), its Start moved in Teams' Edit series: what Teams' panel shows and what it sends (measured). If Teams keeps the set of days, OST does too; if Teams reduces it to the new start's one weekday and place, OST's 0.6.5 behaviour stays, with a note; if Teams refuses or shows no repeat, OST refuses with its kept-repeat sentence
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the day choices from the rule (repeat_choices.mjs) and offer them in the time panel and Set recurrence for your own events (Outlook update); new events stay off until the middle tier is measured (relativeForNew).
2. Send the picked choice: Outlook RelativeMonthly/RelativeYearly (Rust's 4 | 6 arm), a kept series as read while its choice stays; a Start move takes the new start's day, as the radio shows and Teams sends.
3. The choices are one keyboard group (RovingColumn), focus kept across a pick.
4. Tests (node, QML, Rust) with red drills; live slot rel1: the edit path E1-E4 first, then new series r1-r3, y1.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 (calendar agent), AC #5 answered for what Teams shows (cal62c, 18:58–19:07 UTC, testpc1, Teams 26334, test1): two series made through Graph from Mon 2027-02-01, 'first weekday' (relativeMonthly first, Mon-Fri) and 'first mon wed' (first, Mon+Wed). Teams shows only "first" for a set of weekdays: Edit series reads "Occurs every first from 9:00 AM to 9:30 AM effective Mon 2/1/2027" and the panel "Occurs every first . Choose an end date." With the Start date moved to 2/8/2027, Teams derives the pattern again from the new start date: both read "Occurs every second Monday from 9:00 AM to 9:30 AM effective Mon 2/8/2027" (the weekday set and Wednesday dropped). What Teams sends is not measured: two clicks on Save sent no change request and the form stayed open; Graph after unchanged; all deleted (left=0). R4 ('fourth thu 2' opened from today): not read (no 'Occurs every' button found in that form); left open, no slot of its own.

Also from cal62c's picture of the panel after the move (cal62b_r_wk_panel1.png): the month choices offered are "On day 8" and "On the second Monday" (the latter selected), and the time suggestions below still read "Occurs every first Monday". No error or missing entry is shown; "Choose an end date" is the ordinary link, not marked. Why Save sent nothing is not known (the Start date field still had the cursor when Save was clicked).

2026-12-25 (calendar agent), local branch task-1098-relative-repeat:
- A series moved by the Start date: a month's or year's whose day the form shows takes the new start's day (startSet), as Teams sends it (calrel2). A rule the form can't show ("the first weekday", no choice) keeps its rule as read and only its range moves. Teams SHOWS such a rule re-derived after a move (cal62c: "On the second Monday" for Feb 8); what it SENDS for it wasn't captured. OST sends it as read until that is measured.
- Not in this change: askSuggestions still asks findTimes with absoluteMonthly/absoluteYearly for a relative rule, so the suggestions look at other days (as before; the shape Teams sends there isn't measured).
- Not in this change: after "last" is picked on Dec 24 the Start is Dec 31 and "fourth" is no longer offered; rel1's step T notes what Teams' panel offers then.

Open, not measured (2026-12-25, #994 review): in Set recurrence, On the last Thursday on a monthly series from Thu Dec 24 whose Until is before Dec 31 moves its first day to Dec 31; what Teams does with that Until (moves it with the start, or refuses the save) isn't measured. OST moves it as a moved Start date moves it (SeriesStart.afterMove; with the end-keeping change of the task-1147-1154 branch under it, keeping its distance in days), so the repeat never ends before it starts (cd522c688, tst_calendar_repeat_choices test_last_in_set_recurrence_moves_an_end_before_it). For the next slot with Teams' form open: such a series, last picked, what the form shows and what Save sends.

Built so far on task-1098-relative-repeat (#994): the day choices read from the rule and offered in the time panel and Set recurrence for your own events; the picked choice sent to Outlook (RelativeMonthly/RelativeYearly), a kept series as read while its choice stays; a moved start sends the place the form names on both kept paths; a new event's relative choices still off (relativeForNew).

2026-12-25 (calendar agent), rel2 (22:00–22:45 UTC, testpc1, Test 1's own calendar, a harness build of task-1098-relative-repeat with the relative choices on for a new meeting; created through the middle tier, read back through Graph, deleted, gone on the server's word: 3 deleted, 0 left):
- r1 the fourth Thursday from Dec 24: stored relativeMonthly interval 1 thursday fourth, range noEnd 2026-12-24; first two 2026-12-24, 2027-01-28: MATCH.
- r2 last picked on Dec 24: the form moved the start to Dec 31; stored relativeMonthly thursday last, range from 2026-12-31; first two 2026-12-31, 2027-01-28: MATCH.
- r3 the fourth Thursday of December, yearly: stored relativeYearly interval 1 thursday fourth month 12; first two 2026-12-24, 2027-12-23: MATCH.
So the middle tier takes the form's numbers shape for a new relative series ({dayOfTheWeek, dayOfTheWeekIndex}, Sunday 0, First 0 … Last 4).
- y1 yearly by date on Dec 24 was refused: 400 ErrorInvalidRequest, "Failed to execute Office365 backend request CreateEventRequest_User" (OST's yearly shape).
- Not measured in Teams: what the kept paths do with Outlook's Day, Weekday and WeekendDay rules ("the first weekday") at a new start; OST keeps them as read.
- Still open: a live read of what the time suggestions (findmeetingtimes) do with a relative pattern; the shape is in the code (suggestionPattern), not captured.

2026-12-26 (calendar agent), tl1 (00:05–00:20 UTC, testpc1, Teams 26334.1708.5530.6563, Test 1), AC #5: "first mon wed" (relativeMonthly first, Monday and Wednesday, numbered 6 from Mon 2027-02-01) in Edit series, its Start date moved to 2/8/2027: the panel's words and picked radio follow the new start, "Occurs every first … effective Mon 2/1/2027" with "On the first Monday" before, "Occurs every second Monday … effective Mon 2/8/2027" with "On the second Monday" after. What a save then sends was not measured (the save's click isn't proven to have hit), nor step T.

2026-12-26 (calendar agent), the time line's head on #994's branch (as it goes onto #1012) reads the day the rule names (RepeatChoices.ruleDay). Every month's or year's repeat carries one, as all are made by RepeatChoices.rule through makeRecurrence (a new series, Set recurrence, the time panel's pickers, a series read through fromGraph from any client, this and following through scopedRecurrence), so it is never null there.

Built so far (#994): in:
- The day choices are read from the rule and offered as Teams words them ("On day 24", "On the fourth Thursday", "On the last Thursday" late in the month; a year's "… of December"). They appear in the time panel and in Set recurrence of your own monthly or yearly series. They follow a moved Start date, and day 31 offers only "last", as measured in Teams' panel (#1).
- An existing series opens with its matching choice picked. A save that changes nothing sends no rule. A rule the form can't show picks no choice and goes out as read (#3).
- A changed choice is sent as Outlook's RelativeMonthly or RelativeYearly. A Start move sends the new start's place or day (calrel2). A yearly count other than 1 is refused on Outlook's path before anything is sent.
- The time line uses tl1's words.
- Tests in node, QML and Rust (the request shapes), each with red drills.
Still open, and why:
- #2: OST doesn't offer the choices for a new meeting or for a team's or shared calendar (Graph or the middle tier). rel2 measured the middle tier's numbers shape for a new relative series, and it refused OST's yearly-by-date shape (400). New meetings keep the choices off until that path is put right and measured.
- #4: #994 doesn't update the 0.6.5 changelog's pointer to Teams or Outlook for repairing a "day 24" series. The tests and drills part is in.
- #5: the live part is open: what Teams sends after the Start of a set-of-weekdays series moves, and what Teams does with an Until before the new day. Both are tl2's, 07:15–07:43 UTC.

2026-12-26 (coordinator's wording, calendar agent recording): #4's second half was reworded. The old wording was: "the 0.6.5 changelog's pointer to Teams or Outlook for repairing a 'day 24' series is updated". That pointer was never in 0.6.5's changelog or release text (searched 2026-12-26: CHANGELOG.md, changelog.d, the v0.6.5 release body, git log --all -G). The description's sentence about it is corrected the same way. The sentence goes into changelog.d/TASK-1098.added.md with the next calendar PR for this task; #994 is already on main.

Built so far (#1032): the changelog sentence for #4. changelog.d/TASK-1098.added.md now says that a series on your own calendar which OST before 0.6.5 rewrote as "on day 24" can be put back to "On the fourth Thursday" in OST, with an end date again if it had one. It also says a count of meetings can't be set again in OST, so its last meeting's date is used as its end instead. Checked against main: the form sets the day choice and Until, and no count. #4 waits for #1032 on main.

2026-12-26 (calendar agent), tl2 (07:15–07:30 UTC, a Windows test PC, Teams 26334.1708.5530.6563, Test 1's own calendar; every event deleted, gone on the server's word):
- R5, #5's live part. Two series made through Graph from Mon 2027-02-01, each relativeMonthly first, numbered 6: "first weekday" (Mon–Fri) and "first mon wed" (Monday and Wednesday). In Teams' Edit series:
  - Before the move: the time line read "Occurs every first … effective Mon 2/1/2027 until Sat 7/3/2027", and the radios were "On day 1" and "On the first Monday" (picked).
  - With Start date moved to 2/8/2027: "On day 8" and "On the second Monday" (picked). The panel's sentence read "Occurs every second Monday from 9:00 AM to 9:30 AM effective Mon 2/8/2027", with no until.
  - Saved (Teams asked "If you changed specific events in the series, your changes will be canceled…"; Save). UpdateCalendarEvent sent RelativeMonthlyRecurrence Second Monday, Interval 1, with NoEndRecurrence from 2027-02-08. Graph then read both as relativeMonthly second Monday, noEnd.
  - So Teams reduces a set of weekdays to the new start's one weekday and place, and it also drops the series' count (6 meetings became no end).
  - OST keeps such a rule as read and moves only its range, count kept (test_an_unshowable_rule_moved_by_the_start_date_stays_as_read). This difference is on purpose: OST keeps the rule and the count, so nothing of the person's is lost. What Teams does when a series' Until falls before the new start was not part of tl2 and is still open.
- T, "last" picked on the fourth Thursday Dec 24, 2026 (not the month's last): Teams' Start date stayed 12/24/2026. The sentence read "Occurs every last Thursday from 2:00 PM to 2:30 PM effective Thu 12/24/2026", and "On the last Thursday" was picked. It was discarded unsaved, so what Teams sends for it isn't read. OST moves the Start date to Dec 31 on that pick: this differs from Teams' form.

2026-12-26 (calendar agent), #4 met: the changelog half is on main as 88a5cfbfd (#1032, merged 08:13 UTC), changelog.d/TASK-1098.added.md's sentence on putting a 'day 24' series back to 'On the fourth Thursday' in OST, with its end date as the end and no count. The tests and red drills half is #994's (main 641d476af): node, QML and Rust request-shape tests, each with its red drill, as in 'Built so far (#994)'.
<!-- SECTION:NOTES:END -->
