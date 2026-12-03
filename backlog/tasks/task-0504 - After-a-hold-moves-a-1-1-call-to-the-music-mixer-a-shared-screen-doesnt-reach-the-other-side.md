---
id: TASK-0504
title: >-
  After a hold moves a 1:1 call to the music mixer, a shared screen doesn't
  reach the other side
status: To Do
assignee: []
created_date: '2026-12-03T12:59:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0480 (2026-12-03). A hold in a 1:1 call moves both sides' media to Teams' music mixer (newOffer, fromMixer, application/sdp-ngc-0.5), and after the resume the call stays there (its answers keep coming fromMixer). Sharing then works for the sharer (re-offers in 0.5 are answered, the call stays up, since TASK-0480), but the other side shows nothing: OST Test 2 in OST (testpc1) and OST Test 2 in Teams desktop (testpc2) saw no shared screen from OST Test 3 after a hold and resume. OST answers the mixer's offer as a plain call (not as a meeting: MidMap::for_meeting_offer) and turns down its x-data line, so the processor gets no media control plane (source ids, subscriptions) from us. Evidence: docs/qa/remote-control/b-hold-then-share.txt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a hold and resume in a 1:1 call, OST's shared screen shows in Teams desktop and in OST on the other side
- [ ] #2 After a hold and resume, the other side's shared screen shows in OST
- [ ] #3 What Teams desktop does after a hold (stays on the mixer or moves back) is measured and matched
<!-- AC:END -->
