---
id: TASK-1260
title: >-
  Calendar: a new weekly series' default weekday follows the Start date as in
  Teams
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-27T03:25:00Z'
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
- [ ] #1 Measured in Teams 26334's form, each case with what Teams sends or what Graph reads back, and from Teams' own code where it shows the rule: (a) the default weekday untouched and the Start date moved; (b) a weekday picked by hand and the Start moved; (c) the default day touched and set back to the same day, then the Start moved (does it count as picked or as default?); (d) several weekdays chosen and the Start moved; (e) a monthly series ("day 9") when the Start moves to another day. Recorded in the notes before anything changes in OST
- [ ] #2 OST's new series does what #1 measured in each case, and OST changes nothing in this behaviour before #1 is recorded
- [ ] #3 Red drills for each case of #2, each failing the test it should
- [ ] #4 Checked live against Teams on one weekly series with the default day and the Start moved, both read back through Graph
- [ ] #5 The changelog line tells people that a new weekly series' day now follows the Start date as in Teams
<!-- AC:END -->
