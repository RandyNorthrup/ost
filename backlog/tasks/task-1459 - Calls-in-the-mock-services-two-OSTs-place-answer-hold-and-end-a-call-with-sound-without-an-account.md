---
id: TASK-1459
title: >-
  Calls in the mock services: two OSTs place, answer, hold and end a call with
  sound, without an account
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2027-01-01T02:30:00Z'
labels:
  - calls
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's calls can be tried whole only with two signed-in accounts. Its unit tests cover the pieces (the invitation and its answer, the media sockets, hold) against stand-ins of their own, and the integration flows (tools/coverage/flows, docs/testing/coverage.md) run the real program against ost-mock-services, which has a chat service and a push channel but nothing of a call: a flow starts one OST, and no call can reach it.

Wanted: the mock services pass a call between two OSTs on one machine, each with its own made-up account and its own stand-ins for microphone and speaker, so that what a call does can be checked in the real program without an account, and in the Coverage workflow. Test code only: nothing of it is in a release.

Not meant here: what Teams' service itself does. A check that asks for the live service or for Teams on the other side stays one. Meetings, video and sharing come later, in tasks of their own, once a call between two people holds.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One OST calls the other through the mock services in a flow: it rings there, it is answered, and both call windows show the call as connected
- [ ] #2 A tone played into one side's stand-in microphone is found in the other side's stand-in speaker, in both directions, with the recording as the proof
- [ ] #3 Hold and Resume: no tone arrives while the call is held, it does again after Resume, and the other side shows that it is on hold
- [ ] #4 The call ends on both sides when either hangs up, when the ring is declined and when nobody answers, and the next call works
- [ ] #5 What the mock services answer and push for a call has the form Teams' service was seen to use, with the place it comes from named in the code; names, ids and addresses are made up, and nothing leaves the machine
- [ ] #6 A release holds none of it (tools/ci/no-test-support.sh stays green), and the flow keeps to the Coverage workflow's time for all flows
- [ ] #7 Each of the first four is red when its part in OST is broken on purpose
- [ ] #8 docs/testing/coverage.md says what a call in the mock services can show and what it can't
<!-- AC:END -->
