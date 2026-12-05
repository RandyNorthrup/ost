---
id: TASK-0538
title: >-
  1:1 call: a share running when the call moves to Teams' mixer (hold) stops
  reaching the other side
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T19:40:00Z'
updated_date: '2026-12-05T00:02:00Z'
labels:
  - calling
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found live on Teams desktop 26334 (testpc1), TASK-0523 work, 2026-12-04: OST places the call, shares its screen (Teams offers Take control), holds and resumes. The hold moves the call to Teams' mixer (incoming.rs answers the move as a meeting with a fresh WebRtcAudioSession). The camera is handed to the new session (set_camera), but the share isn't: the fresh session starts with share None, the old session's sender is dropped with it, and OST's UI still says sharing=true. Teams shows nothing of the share after the resume; starting the share again works (TASK-0504 run C/E: a share started after the hold reaches Teams). A re-described UpdateMediaDescriptions after the resume doesn't help: is_sharing() is false on the new session.

Built so far: the move, the mixer's description link and the 406/491 retry (TASK-0504); the camera handover in handle_reoffer (incoming.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 If it can't be carried over, the share ends visibly in OST's UI (no sharing=true with nothing sent)
- [x] #2 As Teams desktop does (26334 and 26304 end their own share at a hold, either side's), a hold ends OST's share visibly; sharing again after the resume reaches the other side (live on both versions)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture what the hold move does to our share (SDP, roster, media) on 26334 and 26304, and what Teams desktop does with its own share at a hold.
2. Match Teams: the share watch ends our share when the call is held (ours or the peer), including one lost with the media session the move replaced.
3. Live on both versions; certification rows; merge gate.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A hold now ends OST's share, as Teams desktop's own hold ends its share. Before, the share was lost silently with the media session the hold replaced.

Investigation (live, Teams 26334 and 26304; docs/qa/remote-control/hold-share-live.txt):
- The hold moves a 1:1 call to Teams' mixer in a new media session. The SDP was right: the mixer's sharing line (mid 3, sendrecv, no a=content line) was answered sendrecv with our SSRC. A re-INVITE isn't how a share is announced there; it is described.
- The new session had no share. The screen sender belonged to the session the move replaced, which stopped with its capture, so nothing was sent. is_sharing() was false, so every UpdateMediaDescriptions, including one re-sent after the resume, said recvonly (the roster showed our sharing stream recvonly). Meanwhile OST's window said it was sharing.
- Teams desktop never carries a share through a hold. At its own Hold it first re-offers without its sharing line; it also stops sharing when the other side holds (S6); and it isn't sharing after the resume.

Fix (desktop/src/backend.rs):
- The share watch ends our share when the call is on hold. That covers our Hold and the other side's when a re-offer says so.
- It also ends a share lost with the replaced session, so the window shows Share again.
- On Teams' mixer, only the roster says the other side holds; that change ends our share too.

Live after the fix, on both versions:
- OST's Hold ends its share. During the hold Teams shows neither the share nor Take control.
- After the resume, a new share shows with Take control.
- Teams' Hold ends OST's share.
- Certification row S7; known limits updated.

Considered and dropped: carrying the sender into the new session. That would make OST keep sending its screen through a hold, which Teams never does.
<!-- SECTION:FINAL_SUMMARY:END -->
