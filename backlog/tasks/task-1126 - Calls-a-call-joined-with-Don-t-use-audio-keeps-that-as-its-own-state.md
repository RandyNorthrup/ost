---
id: TASK-1126
title: 'Calls: a call joined with Don''t use audio keeps that as its own state'
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-24T00:00:00Z'
updated_date: '2026-12-25T19:59:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call joined with Don't use audio read that choice back from the devices at each step, so hold, resume or being brought back into the call could lose it. This file was never written when the number was given out; it is filled in at the 2026-12-25 backlog collection from the commit that names the task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Joining with Don't use audio is a state the call holds from the join through hold, resume and being brought back, with tests
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the commit: 871e91d56 (in v0.6.6 and v0.6.7; on main through 3b0e6bc64, Merge v0.6.6 into main). webrtc_audio.rs holds the choice as the call's own state; tests in webrtc_audio_tests.rs and outgoing_net_tests.rs (9 files, 622 lines added).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Joining a call with Don't use audio is now a state the call itself holds, from the join through hold, resume and being brought back, instead of being read back from the devices each time (871e91d56, with tests in webrtc_audio_tests.rs and outgoing_net_tests.rs). Shipped in v0.6.6.
<!-- SECTION:FINAL_SUMMARY:END -->
