---
id: TASK-0778
title: >-
  Decorate (AI backgrounds) and organization meeting backgrounds with Teams
  Premium, as Teams 26334
status: To Do
assignee: []
created_date: '2026-12-13T19:04:00Z'
labels:
  - calls
  - video-effects
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0641, whose live checks ran on a tenant without Teams Premium: Decorate was documented as not available (styleMyRoomEnabled needs Teams Premium; Teams desktop showed no Decorate tile on testpc1, 2026-12-11) and organization backgrounds were checked only with no branding policy. test1/test2/test3 now have Teams Premium (trial until 2027-01-12). Re-read Teams 26334's background effects pane once the licence shows: the Decorate tile's place, its flow (Start with the camera off while choosing, themes Clean up / Fancy / Greenhouse / Celebration / Surprise me, Generate, results, apply), strings and geometry; and, once the coordinator applies a meeting branding policy with background images (a tenant policy change goes through the coordinator), the organization images' order, banners and the 'required' case. Match OST (desktop video effects pane, src/api/meeting_branding.rs, video_backgrounds.mjs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Decorate is offered in OST where Teams 26334 offers it to a Premium-licensed user, in Teams' place, with Teams' flow, strings and geometry, checked side by side
- [ ] #2 Decorate's generated backgrounds apply to the outgoing video as in Teams (or the generation service OST can't reach is documented with Teams' own request)
- [ ] #3 With a tenant branding policy (through the coordinator), organization backgrounds show in Teams' order with Teams' banners, checked side by side
<!-- AC:END -->
