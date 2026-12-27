---
id: TASK-1316
title: >-
  Pre-join: what the meeting changes while the pre-join window is open reaches
  the call you join
status: To Do
assignee: []
created_date: '2026-12-27T16:01:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While the pre-join window is open, OST has already placed the call (the preheat), and the meeting's updates for it come in. tagged_call_logic::preheat_event keeps only the breakout rooms and the compliance recorders of them, and the pre-join's watcher takes the masking and the meeting's checks. Join now then shows the call as the service's first answer described it (JoinedView::of: the capability, the timer, the live event's phase, recording consent, phone audio), up to a minute old. A meeting locked, its attendees' mics turned off, a timer started or a webinar begun in that minute shows only when another update comes. The same goes for updates between the answer to the join and the moment the call is stored (OutgoingCall in the slot): in OST's logs of recorded joins the service sent updates 3 and 4 in that time. Found by reading while TASK-1286 was built; not seen as a fault in a real meeting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams' web client takes from an update while its call is preheated is read in its code and noted here
- [ ] #2 Join now shows the meeting's rights, timer, live phase, consent and phone audio as the newest update left them, unit-tested for the preheated call
- [ ] #3 An update that comes between the join's answer and the call being stored isn't lost, unit-tested
<!-- AC:END -->
