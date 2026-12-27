---
id: TASK-1042
title: >-
  Calls: the call-level keep-alive URL moves with the push address, as Teams'
  updateKeepAliveUrl does
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-23T23:47:00Z'
updated_date: '2026-12-27T21:30:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When its Trouter URL changes, Teams sends the call's keepAlive link a callParticipantUpdate with every call callback (call/end, mediaRenegotiation, transfer, controlVideoStreaming, csrcInfo, dominantSpeakerInfo...) built at the new URL (calling-pluginless updateKeepAliveUrl / hF(this, true), read in Teams 26334). OST doesn't: after TASK-0914 the conversation's callbacks move, but the call's own stay at the old address, so call-level pushes (the call ending, re-offers, video and dominant speaker info) may stop after a reconnect on 0.6.x. Find out what happens to a call when the old URL gets no answer (does the call controller end it, and when?), then do as Teams does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured: what happens to a placed call and a meeting when the call's callbacks stay at an old address after a reconnect (call end, re-offers, video subscriptions, dominant speaker), and whether the call controller ends the call, with timings
- [x] #2 On a push address change the call's keepAlive link gets Teams' callParticipantUpdate with every call callback at the new address (checked against Teams 26334's body)
- [ ] #3 Tests against the mock with drills; live: a cut call still ends for OST when the other side hangs up
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (2026-12-27, one PR with TASK-1041): at a new push address the call's callLeg link gets Teams' callParticipantUpdate with every callback OST gave for that call, right after the conversation's update: once per address, one retry. A placed or joined call's leg is kept alive now as an answered one's was, at 0.9 x callKeepAliveInterval after each answer, with Teams' body for it. A retarget moves both to the new leg. Nothing goes once the call ended.

#2: the body, link and callbacks as Teams 26334 has them; tested against the test server for placed, joined and answered calls. Drills, each red as predicted (cloud runs 1042 and 1042c).

Open: #1 (measured) and #3's live part (a cut call still ends for OST when the other side hangs up): booked for 2026-12-28 21:00-23:50 UTC. Compiled only: start_links_update's hand-over to the window and its call site; what they pass on is a function of its own and tested.
<!-- SECTION:NOTES:END -->
