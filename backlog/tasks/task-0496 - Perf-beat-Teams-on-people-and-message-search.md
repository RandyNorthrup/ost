---
id: TASK-0496
title: 'Perf: beat Teams on people and message search'
status: Done
assignee:
  - '@perfbeat'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-03T20:34:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: search_people 847 ms (p90 2.19 s), search_messages 765 ms (loaded). Teams web clean: 460 ms and 661 ms; Teams desktop 517 ms and 868 ms.

Suspected cause: the first search of a session opens two new TCP+TLS connections (about 1.2 s each) and mints the substrate.office.com and Yammer tokens on the keypress path; Teams has them warm. Pre-warm the search connection and tokens (as Teams does when the search box gets focus) and keep them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 search_people and search_messages medians below the faster Teams client's on the same day's scoreboard
- [x] #2 The first search of a session opens no new connection and mints no token on the keypress path
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-measure on current main (linuxlt OST + Teams web, testpc1 Teams desktop), 5 runs each, load recorded
2. Profile the critical path (ost_net/ost_perf request waterfall, qmlprofiler)
3. Fix what still loses; A/B interleaved against main on linuxlt
4. Behaviour harnesses (open-perf, keyed, post view, search) before/after
5. docs/perf/benchmarks.md
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-measured on main 1beddc40: search_people 511 ms and search_messages 753 ms (load 1.1-2.2), against Teams desktop 529/583 ms and Teams web 472/740 ms.
- The connection and the Substrate token were already warm before the first keypress (the focused box's zero-query suggestions). The keypress path opened no connection and minted no token (ost_net: opened=0, token reused). The Yammer token is minted after the results show.
- People: the time was the 150 ms debounce plus the suggestions request. Fix: matching top people show at once (TitleBar.interimGroups), and the service's groups replace them.
- Messages: a second round (each hit's whole message read from its conversation) ran before anything showed. Fix:
  - api::search::search returns the service's rows, which show at once;
  - search::fill then reads the whole messages and the page updates;
  - openSearch asks for the search before switching views.
  Suggestions and search requests are now timed (ost_net).
- After: search_people 51 ms (A/B, load 1.1-2.6); search_messages 567 ms, against main's 651 ms at load 2.3-8.6.
- --search-test and --search-steps gave the same results before and after.

- Clean A/B (batch ab3, load 0.45-0.99, final build): people 463 -> 50 ms, messages 707 -> 499 ms.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
search_people takes 50 ms and search_messages 499 ms. These are medians of 5 cold launches on linuxlt at load 0.45-0.99, A/B with main's 463/707 ms. Teams desktop took 529/583 ms and Teams web 472/740 ms the same day.

Changes:
- Matching top people show while the suggestions load.
- Message search shows the service's rows before reading whole messages, which then replace those rows in place.
- The search request starts before the view switch.
<!-- SECTION:FINAL_SUMMARY:END -->
