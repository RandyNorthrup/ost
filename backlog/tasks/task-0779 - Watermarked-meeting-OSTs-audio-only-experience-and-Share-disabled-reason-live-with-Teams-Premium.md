---
id: TASK-0779
title: >-
  Watermarked meeting: OST's audio-only experience and Share disabled reason,
  live with Teams Premium
status: To Do
assignee: []
created_date: '2026-12-13T19:05:00Z'
labels:
  - calls
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0626 built the Share disabled reasons from Teams 26304's ShareButton rules, including the audio-only case for a meeting with a watermark or screen-capture protection that the client can't enforce, but only from Teams' source: no watermarked meeting could be made without Teams Premium. test1/test2/test3 now have Teams Premium (trial until 2027-01-12). Organize a meeting in Teams 26334 with Meeting options > Advanced protection > Apply a watermark (to shared content / to everyone's video), join it in OST and in Teams, and compare what OST shows (pre-join and in-meeting banners, audio-only stage, Share button state and tooltip) with what Teams shows a client that can't enforce the watermark (read Teams' rules for which clients get audio-only). Pre-join banners are TASK-0625's; this task covers the in-meeting side.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's behaviour for a watermarked meeting is recorded: what an enforcing client (Teams desktop) and a non-enforcing client see, from a live meeting
- [ ] #2 OST joins a watermarked meeting as Teams treats a client that can't enforce the watermark: stage, banners and the Share button's disabled tooltip, checked side by side
- [ ] #3 The test meeting is cancelled afterwards
<!-- AC:END -->
