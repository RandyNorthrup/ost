---
id: TASK-1167
title: >-
  Calls: a REMB under 80 kbit/s takes the camera down to 30 kbit/s and pauses it
  below what video needs, as libwebrtc
status: To Do
assignee: []
created_date: '2026-12-25T19:53:00Z'
labels:
  - calls
  - video
  - network
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After PR #860 a 1:1 sender follows the peer's REMB, but the send estimate never goes under its floor of 80 kbit/s (send_bwe.rs MIN_BPS), so a REMB under that is not followed: the camera keeps sending more than the peer said its link takes. libwebrtc's floor is 30 kbit/s, and its video pauses when the estimate is below what the lowest layer needs (suspend_below_min_bitrate) and comes back when it rises; audio goes on. Raised by the PR's author on #860; the PR stays as it is, this follows it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A REMB under 80 kbit/s lowers the send estimate to it, down to 30 kbit/s, not held at 80 kbit/s
- [ ] #2 Below what the lowest video layer needs, video pauses and comes back once the estimate rises again; audio is not affected
- [ ] #3 Unit tests for both, and a live 1:1 with Teams desktop on a link limited under 80 kbit/s
<!-- AC:END -->
