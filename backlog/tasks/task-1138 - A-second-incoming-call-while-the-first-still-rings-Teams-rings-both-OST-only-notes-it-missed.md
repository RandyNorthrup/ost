---
id: TASK-1138
title: >-
  A second incoming call while the first still rings: Teams rings both, OST only
  notes it missed
status: To Do
assignee: []
created_date: '2026-12-25T07:08:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-1135's review (#975). When an invitation comes while another call still rings and no call is on, OST's on_call_event (incoming_action) finds the slot busy and call waiting refusing (can_wait: a call already rings). So the second call is only noted as unanswered while busy, with no toast and no ringer. If the first call is then answered and the second call's invitation is delivered again, it is "Again" (already noted) and still doesn't ring, although call waiting could ring it now. This was the same before #975.

Teams 26334 keeps one incoming-call notification per call (CallingNotificationService: callIncomingNotifications, keyed by teamsCallId, in 648378-c36a2a5617be94fe.js; createOrUpdateNotification adds one per incoming call and dismissIncomingCallNotification takes off only its own). That suggests Teams shows a toast for each of two calls ringing at once. It hasn't been measured live yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334 desktop is measured with test accounts only: two calls ringing at once (what each shows, toast and ringer), answering one while the other still rings, and the other's invitation delivered again after that
- [ ] #2 OST treats a second call that comes while the first still rings the way the measurement shows Teams does, instead of only noting it as unanswered
- [ ] #3 A second call noted while the first rang, whose invitation is delivered again after the first was answered, rings as a waiting call when Teams would ring it then
- [ ] #4 Each has a behaviour test, red-drilled
<!-- AC:END -->
