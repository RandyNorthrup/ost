---
id: TASK-0876
title: >-
  Calls: a call that gets no roster pushes (first join to a new meeting, slow
  preheat) shows no recording notice; detect and recover
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-17T17:18:00Z'
updated_date: '2026-12-17T17:19:00Z'
labels:
  - calling
  - compliance
  - meetings
dependencies: []
references:
  - desktop/src/backend.rs
  - src/calling/outgoing.rs
  - https://github.com/RandyNorthrup/ost/pull/425
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call can get no pushed rosterUpdate at all: measured live 2026-12-17 16:53 UTC (TASK-0642's AC #6 run A1, ost-test4 with test-infra's recorder VM): the first join to a freshly created meeting, whose preheat took 9.4 s (conversation POST 16:53:46.9, answer 16:53:54.7, against about 4.7 s in the runs after it). For that whole call OST got only the join answer's empty roster and its own getAllParticipants fill: no participantCounts, no recorder entry, no departures, though the compliance recorder was invited at 16:53:49.5 and recording at 16:53:54.488 (the bot's own timeline, testinfra/recorder/timeline-1217-1650.txt). Trouter was connected 4.4 s before the preheat, as in the runs that got their pushes.

Impact: everything that comes only as a roster push goes missing for that call. Above all the compliance-recording notice and indicator (Teams' "Recording has started. Your org policy requires that this meeting be recorded."): a missed recording notice is a compliance problem. Also others joining or leaving, roles, mutes. The notice is only as good as the roster pushes reaching OST; the PR must say so plainly.

Fix direction to evaluate (the coordinator's): if no pushed rosterUpdate arrives within N seconds of the join (N from the healthy runs: their first pushes came within about 0.5 s of the join answer), read the roster once through the scope that works (getAllParticipants with scope "call"), and re-subscribe or re-preheat the call's push delivery; then show what it finds, the recorder included. Known so far: getAllParticipants "call" lists participants without endpoint metadata (so it can't carry a recorder's recording state by itself); the conversation's "subscribe" link answered 405 to a POST with {}, {from} and {from, subscriptionTypes} (2026-12-17 probe), so how Teams subscribes is still to find; every other getAllParticipants scope and searchParticipants answered 400.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A call whose roster pushes don't arrive within N seconds of the join is detected and logged (the call, the wait, what was missing)
- [ ] #2 On detection OST recovers the roster (participants and their states) and the push delivery for that call, without a rejoin the user sees
- [ ] #3 A compliance recorder in such a call shows Teams' recording notice and indicator once recovered
- [ ] #4 Tested with a forced slow preheat in the test harness
- [ ] #5 Live: the first join to a freshly created meeting repeated several times with the recorder (ost-test4, test-infra's recorder VM); how often pushes go missing and how often recovery shows the notice, recorded here
<!-- AC:END -->
