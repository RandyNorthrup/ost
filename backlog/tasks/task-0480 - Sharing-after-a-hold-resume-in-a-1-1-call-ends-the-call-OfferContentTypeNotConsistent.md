---
id: TASK-0480
title: >-
  Sharing after a hold/resume in a 1:1 call ends the call
  (OfferContentTypeNotConsistent)
status: To Do
assignee: []
created_date: '2026-12-03T10:08:00Z'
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
- [ ] #1 After a hold and resume, sharing a screen in a 1:1 call starts and the call stays up (live check)
- [ ] #2 Our re-offers use the content type the call negotiated last (unit test)
<!-- AC:END -->
