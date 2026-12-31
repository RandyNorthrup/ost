---
id: TASK-1440
title: >-
  Calls: a recording's question that names no call asks in every call it could
  be of
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-31T17:38:00Z'
updated_date: '2026-12-31T20:44:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With a meeting on hold and an answered call shown, a recording consent update without a call tag and without a call id went to the held meeting alone. Somebody called into a meeting that is being recorded kept an open microphone and was not asked. The roster an answered call gets with its answer went the same way, people included, once anybody in it had agreed to a recording. OST 0.6.15 has the fix; this brings it to main. Found by reading the code, not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An update that names no call and asks for our agreement asks in the call shown at once and in every held call on Resume, each with its microphone shut
- [x] #2 An update that names no call, or a call id nobody here knows, never ends a question and never counts as our agreement
- [x] #3 The roster of an answered call's own answer is the shown call's, also when somebody in it has agreed to a recording
- [x] #4 Tests for each, red in their drills
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An update that names no call is given to no call alone: if it asks for our agreement, the call shown asks at once and every held one on Resume, each with its microphone shut; that a recording asks no more, or that we agreed, isn't taken from it. A call id nobody here knows is treated the same way, also with nothing on hold. The roster of an answered call's own answer is always the shown call's. Checked in cloud run 1440a at 5b5f4efb27 (the same change before its rebase): 5326 engine and 1926 desktop tests pass; 8 faults put in on purpose, in 6 groups, each turn exactly the predicted tests red. Not seen live: the tests use the mock server.
<!-- SECTION:FINAL_SUMMARY:END -->
