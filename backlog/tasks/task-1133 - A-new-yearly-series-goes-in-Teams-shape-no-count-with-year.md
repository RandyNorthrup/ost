---
id: TASK-1133
title: 'A new yearly series goes in Teams'' shape: no count with year'
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T04:17:00Z'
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
- [ ] #1 A measured create (test account, deleted after, gone on Graph's word) shows how the middle tier reads OST's yearly pattern: Graph's pattern, interval, month, day and the first two occurrences
- [ ] #2 A new yearly series is sent in the shape Teams sends, or the measurement shows OST's shape gives the same series, with the capture named in the notes
- [ ] #3 A test holds the sent shape
<!-- AC:END -->
