---
id: TASK-1423
title: >-
  Calls: "Call me" can be given up too early, by the timer of an earlier try or
  of another meeting, and a held meeting never gives it up
status: To Do
assignee: []
created_date: '2026-12-31T03:45:00Z'
updated_date: '2026-12-31T03:45:00Z'
labels:
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by reading on 2026-12-31 (with TASK-1156), not seen live. Teams gives a "Call me" 120 s to connect. OST starts a timer for that (call_me_back in desktop/src/backend_calling.rs), and when it ends, gives up whatever "Call me" is waiting in the call that is shown then:

- A second try in the same meeting is given up when the first one's 120 s are over. Failed after 15 s and tried again at 20 s, it gets 100 s.
- Hold the meeting, join another and press "Call me" there: the first meeting's timer gives up the second one's call, and shows the first number as failed.
- The held meeting's own "Call me" is never given up, as the timer looks only at the call shown. If asking for it fails while the meeting is held, that isn't kept either. Today the window shows nothing of a "Call me" after Resume. Once TASK-1156 keeps its state, it would show as calling without end.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A "Call me" is given up only when its own 120 s are over, not by an earlier try or by one in another meeting
- [ ] #2 A held meeting's "Call me" that fails, or is not answered in 120 s, shows as failed after Resume, with its own number
- [ ] #3 A test for each case, red without the change
<!-- AC:END -->
