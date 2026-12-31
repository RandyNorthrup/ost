---
id: TASK-0800
title: >-
  Week view: an all-day bar that runs past the view ends in its end date, as
  Teams 26334 (Dec 21 ›)
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-14T03:26:00Z'
updated_date: '2026-12-31T17:38:00Z'
labels:
  - calendar
  - all-day
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An all-day or multi-day bar in the Week view's all-day strip that runs past the last day shown ends in its end date and a chevron in Teams 26334: "OST audit dense across weeks" (Fri Dec 18 16:00 to Mon Dec 21 10:00) reads "Dec 21 ›" at its right end. That's a DIV 37 x 15 at the bar's end, 11 px/400, #323232 in Light. Its accessible name is "OST audit dense across weeks, 4:00 PM Friday, December 18, 2026 to 10:00 AM Monday…". OST's bar just runs to the strip's end. Measured on Teams desktop 26334 on testpc2 as OST Test 2, 1600 x 852, Week view of Dec 13-19, Light (and in the Dark capture), 2026-12-14 03:10-03:25 UTC (2026-12-13 19:10-19:25 PT); OST's matching capture is from current main at 1008x650 and 1600x900 (2026-12-13 20:47-20:55 UTC). The test events are the "OST audit dense …" set on test2's calendar, deleted afterwards. Check also whether a bar that started before the first day shown begins with its start date and a chevron.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A bar that runs past the last day shown ends in its end date and a chevron, with Teams' size, font and colour
- [x] #2 One that starts before the first day shown is checked against Teams too
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in Teams desktop 26334 on testpc2 as OST Test 5 (slot s1021, 2026-12-31 17:03-17:11 UTC, Light, Dark and High contrast; the weeks of January 10 and 17, 2027 at 1516 x 796; test events deleted): an all-day bar January 14-19 marked free and a timed one Friday 4 PM to Monday 10 AM.
- Past the last day shown: the bar reaches that day's end (no 12 px gap) and ends in its last day and a chevron: "Jan 19" at 11 px / 400 in the title's colour (#414141, #C3C3C3, #E6E6E6 free; #323232, #FFFFFF, #000000 busy), 4 after the title's room, then a 12 px chevron, 8 from the bar's end.
- Begun before the first day shown: yes, the same at its start: the chevron 9 in, then "Jan 14", 4 clear before the title.
- The title is centred in the room left, clipped and not elided when it's too long, and starts 2 in.
- The show-as bar is 6 wide with a 1 px edge in the full colour (OST's was 4).
- The names: "..., all day event, Thursday, January 14, 2027 to Tuesday, January 19, 2027, Free" and "..., 4:00 PM Friday, January 15, 2027 to 10:00 AM Monday, January 18, 2027, Busy".
OST drew the same two weeks with the same events offscreen in the three themes; laid under Teams' pictures the bars, dates, titles and colours match (the test runner draws no icons, so the chevrons are checked by place). Pictures: s1021/{light,dark,hc}-week{1,2}.png and 0800/side.png with the calendar agent.
Not read in Teams: a bar too narrow for its days and title (OST then shows the title alone), an event that ends at midnight (OST: the day before is its last), Month.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An all-day bar that runs past the days shown ends in its last day and a chevron, one begun before them starts with its first day, as in Teams 26334; its name has the days or times. In Day, Work week, Week and Split view.
<!-- SECTION:FINAL_SUMMARY:END -->
