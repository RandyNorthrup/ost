---
id: TASK-0787
title: 'Event page bar: its last buttons run under Join and Chat on a narrow window'
status: To Do
assignee: []
created_date: '2026-12-13T21:39:00Z'
labels:
  - calendar
  - bug
  - layout
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On current main (68f091e1) the event page's command bar (MeetingForm, Outlook's page) drew its last buttons under the Join and Chat group once the window was narrow: at 1008x712 the … (More options) sat at x 697-717, 3 px under Join's icon at 714-734, in Light, Dark and High contrast (--cal-overlaps on testpc2 as ost-test2, 2026-12-13 21:16-21:32 UTC / 13:16-13:32 PT). The left row never measured its room against the right group (since TASK-0271, 86b5aeb1, 2026-11-24). An unanswered invitation's bar is longer and collides sooner. Found in the overlap sweep after Randy saw overlapping UI on linuxlt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 At every window width OST allows (800 px up), nothing on the event page's bar overlaps (the --cal-overlaps check: 0 on the page), for your event, your Teams meeting and an unanswered invitation
- [ ] #2 The items that don't fit go under the bar's …, from the end, as Outlook's command bar folds them, and work from there (a menu as its submenu)
- [ ] #3 A unit test covers how many items fold for a given room
- [ ] #4 Checked in Light, Dark and High contrast
<!-- AC:END -->
