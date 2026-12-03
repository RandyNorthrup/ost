---
id: TASK-0480
title: >-
  Sharing after a hold/resume in a 1:1 call ends the call
  (OfferContentTypeNotConsistent)
status: Done
assignee:
  - '@claude-a0478'
created_date: '2026-12-03T10:08:00Z'
updated_date: '2026-12-03T14:18:00Z'
labels:
  - calling
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0473's live check on linuxlt (OST Test 2 calling OST Test 3, both OST): the callee held and resumed; the hold moved both sides' media (re-offer answered moved=true, the music-on-hold mixer's offer). The caller then shared a window: its share re-offer (mediaNegotiation, contentType signaling::OFFER_CONTENT_TYPE) was refused by the call controller with "InternalDiagCode: OfferContentTypeNotConsistent" and the call ended on both sides. The same share without a hold first works. Likely our re-offers must use the content type the call negotiated last (application/sdp-ngc-1.0 after a mixer's offer), as reanswer_content_type already does for answers. Check what Teams desktop sends in the same sequence.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a hold and resume, sharing a screen in a 1:1 call starts and the call stays up (live check)
- [x] #2 Our re-offers use the content type the call negotiated last (unit test)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce OST to OST on linuxlt (hold, resume, share) with the call events dumped
2. Read the content types of every offer in the call
3. Re-offers carry the type of the call's last offer; unit test
4. Live re-check
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Reproduced 2026-12-03 on linuxlt (OST Test 2 calling OST Test 3, both OST, main with #178): the callee held; the music mixer moved the caller's media with two offers in contentType application/sdp-ngc-0.5 (newOffer true, fromMixer true; then a plain one); OST answered both in 0.5. After the resume the caller's share re-offer went out in application/sdp-ngc-1.0 and the call controller answered call/rejection 410/301028 "OfferContentTypeNotConsistent" and ended the call (decoded Trouter frames). The call started in 1.0 (our offer), Teams desktop's own answers are application/sdp, so the rule is about offers: a call's offers keep the last offer's type.
- Fix: the media session keeps the content type of the call's last offer (ours start in OFFER_CONTENT_TYPE; each offer we answer that names one sets it, and a moved session inherits it); request_reoffer sends that type (outgoing and answered calls). Unit test reoffers_follow_the_calls_last_offer_content_type.

- Live on the fix (2026-12-03): OST Test 3 (linuxlt) calling OST Test 2 (OST under WSL on testpc1, --hold-test): hold, resume, then share, stop, share, stop: each re-offer went out in application/sdp-ngc-0.5, was answered (by the mixer, fromMixer) and the call stayed up until the caller left. Evidence docs/qa/remote-control/b-hold-then-share.txt.
- Left open: after the hold the call stays on the mixer, and the share it accepts doesn't show on the other side (OST on testpc1, and Teams desktop on testpc2 when OST held, resumed and shared). Filed TASK-0504.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Sharing after a hold and resume no longer ends a 1:1 call.

Cause: a hold moves the call to Teams' music mixer, whose offers come in application/sdp-ngc-0.5, and the call stays there after the resume; our share re-offer went out in application/sdp-ngc-1.0, and the call controller rejected it (410/301028 OfferContentTypeNotConsistent) and ended the call.

Changes: the media session keeps the content type of the call's last offer (ours start in OFFER_CONTENT_TYPE; each offer we answer that names one sets it; a session the media moved to inherits it); request_reoffer sends it (placed and answered calls). The re-answer log names the offer's type.

Tests: unit test reoffers_follow_the_calls_last_offer_content_type; live OST to OST on linuxlt/testpc1: hold, resume, share, stop, share, stop with the call up throughout. Follow-up: the share doesn't reach the other side while the call is on the mixer (TASK-0504).
<!-- SECTION:FINAL_SUMMARY:END -->
