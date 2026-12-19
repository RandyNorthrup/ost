---
id: TASK-0906
title: >-
  Calls: a re-offer of ours that is never answered leaves the camera and Share
  stuck for the rest of the call (timeout; glare with the other side's re-offer)
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-19T09:34:00Z'
labels:
  - calls
  - video
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/pull/652#issuecomment-7864692940
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the 2026-12-19 08:45 UTC live check of #652 (leg DESK: Teams desktop 26334.1703.5459.7547 video-calls OST Test 3 on testpc1). OST's camera re-offer, sent 3.7 s after answering, got no answer for the rest of the call (no sdp-reanswer-theirs in the log), so Teams showed OST's avatar for 2.5 minutes; Teams' own first re-offer came about 50 s in, not at about 2 s as usual. In the code, webrtc_audio's pending_offer (our re-offer waiting for its answer) is cleared only by an answer (take_reoffer_answer) or a refusal or failed send (cancel_reoffer). There is no timeout, so when no answer comes, every later camera or Share change in that call fails with 'Another media change is still waiting for an answer', and the camera button stays stuck. When the other side re-offers while ours waits (glare), OST answers theirs from what was last negotiated, and ours is neither sent again nor dropped. Built so far: nothing (sync_unmixed_audio only defers its own re-offer while one is pending).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A re-offer of ours with no answer within the time Teams allows (from Teams' bundle) is dropped: what we send stays as negotiated, the camera or Share button works again, and the user is told as Teams tells them; an answer that comes after the drop changes nothing
- [ ] #2 Glare: when the other side re-offers while ours waits, we answer theirs and then send ours again (as Teams does, from its bundle), so the camera or share starts when that answer comes
- [ ] #3 Red drill: tests for both fail on the old code and pass with the fix
- [ ] #4 Live: turning the camera on and off in a 1:1 with Teams desktop and in a call with Teams web still works (no regression)
<!-- AC:END -->
