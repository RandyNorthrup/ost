---
id: TASK-0523
title: >-
  1:1 calls with Teams desktop 26334: a sharing line added by re-offer is turned
  down, so neither side's share works in a call Teams placed
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T04:00:00Z'
updated_date: '2026-12-04T20:25:00Z'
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
- [x] #1 In a 1:1 call Teams 26334 places, OST shows Teams' share (the re-offered sharing line is answered and received)
- [x] #2 In such a call OST can share its screen (it re-offers the sharing line when the call has none)
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's answer to a 1:1 offer without a sharing line keeps an idle sharing line of its own (not in the answer). When Teams' re-offer adds its sharing line (appsharing_3, bundled, H264 pt 107 like the camera), OST answers it with that line moved to Teams' mid, payload type and profile, and routes its video by Teams' SSRC range; a later share on the same line brings the next range, which OST follows (Teams 26304's second share went to the camera's view before). When OST shares first, its re-offer adds the line (ost_share); later shares by Teams on it show too. Our re-offers restore a line only where the call has it turned down, and the data line taken from Teams is kept in our description, so stopping a share no longer replaces the data line. Live on Teams 26334 (testpc1) and 26304 (testpc2), both now placing calls with audio and video only: Teams' shares show in OST (three in a row), OST requested and was given control (typed into the probe), OST shares on Teams' line or its own and Teams offers Take control, stopping accepted each time (docs/qa/remote-control/1to1-teams-26334-26304-live.txt runs 1 to 3; certification W17b). Found on the way: a share running when the call moves to Teams' mixer (hold) stops reaching the other side (TASK-0538).
<!-- SECTION:FINAL_SUMMARY:END -->
