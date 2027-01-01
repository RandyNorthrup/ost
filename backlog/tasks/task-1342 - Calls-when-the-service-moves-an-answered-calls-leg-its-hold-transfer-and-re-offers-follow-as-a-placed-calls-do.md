---
id: TASK-1342
title: >-
  Calls: when the service moves an answered call's leg, its hold, transfer and
  re-offers follow, as a placed call's do
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-27T19:36:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the service moves a call to another leg (call/mediaAcknowledgement with new links, "Participant retarget was successful."), OST takes the new links for a placed or joined call only. An answered call ignored the message altogether, in 0.6.9 too; since TASK-1042 its keep-alives and hang-up follow, but hold, transfer and re-offers (camera, screen) still go to the old leg. A call held for a waiting one takes no new links either, placed or answered. Teams 26334 takes each link the message names in every call (saveUpdatedCallLinksIfAny), also when it names no callLeg. What someone would notice, from reading the code: after such a move Hold, Transfer, the camera or a share fails in a call they answered; in 0.6.9 hanging up goes to the old leg as well. How likely it is: unknown. The known captures are lobby admissions (TASK-0349), which are joined meetings, and a search of our call test logs found no moved leg at all. Found by the code agent of TASK-1042.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An answered call takes the hold, transfer and re-offer links a mediaAcknowledgement names, each by itself, and keeps those it doesn't name
- [ ] #2 A call held for a waiting one, placed or answered, takes them too, by its own call tag only
- [ ] #3 Tests against the mock server, each red in its drill
<!-- AC:END -->
