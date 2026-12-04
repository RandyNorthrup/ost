---
id: TASK-0523
title: >-
  1:1 calls with Teams desktop 26334: a sharing line added by re-offer is turned
  down, so neither side's share works in a call Teams placed
status: To Do
assignee: []
created_date: '2026-12-04T04:00:00Z'
labels:
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0504 (2026-12-03, testpc1 Teams 26334.1702, OST Test 1 calling OST Test 3 on linuxlt). Teams 26334's call offer has only audio and video (no applicationsharing-video line); OST's answer has the same two, so OST can't share (Share: "This call can't take a shared screen"). When Teams then shares, its re-offer adds the line (appsharing_3, listed in BUNDLE with candidates of its own) and OST answers it with port 0: Teams' share never reaches OST. Teams 26304 (testpc2) offered the sharing line from the start. Evidence: dumps sdp-offer / sdp-reoffer of that run (scratch).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a 1:1 call Teams 26334 places, OST shows Teams' share (the re-offered sharing line is answered and received)
- [ ] #2 In such a call OST can share its screen (it re-offers the sharing line when the call has none)
<!-- AC:END -->
