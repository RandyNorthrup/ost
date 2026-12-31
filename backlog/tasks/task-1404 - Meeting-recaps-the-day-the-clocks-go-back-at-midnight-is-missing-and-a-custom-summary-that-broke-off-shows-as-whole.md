---
id: TASK-1404
title: >-
  Meeting recaps: the day the clocks go back at midnight is missing, and a
  custom summary that broke off shows as whole
status: Done
assignee:
  - '@tests-agent'
created_date: '2026-12-28T11:40:00Z'
updated_date: '2026-12-31T04:08:00Z'
labels:
  - bug
  - recap
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while writing TASK-0657's tests for src/api/recaps.rs. (1) days_in leaves a day out when its first or last moment comes twice, because the clocks go back around midnight (Cuba, Chile, Egypt): that day's meetings are missing from Meeting Recaps, once a year. Teams reads such a time as the first of the two (JavaScript's Date), as clock::earliest does. (2) custom_summary returns what has streamed so far when Copilot's connection ends before the hub's completion message, so a summary cut off in the middle shows as the whole one. Teams (26334, requestCatalystCustomSummary) marks a summary complete only on the stream's completion; an earlier end is an error.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A day whose start or end comes twice is listed, from its first start to its first end
- [x] #2 A summary whose connection ends before the hub completes it is an error, not a summary
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- #1: days_in (src/api/recaps.rs) takes the first of two equal local times for a day's start and its end, with clock::earliest, as JavaScript's Date and so Teams. Test the_day_the_clocks_go_back_at_midnight_is_listed, for clocks that go back at 01:00 (Cuba) and at midnight (Chile, Egypt). Its zones are written out as rules, so it doesn't depend on the machine's zone data. Drills: the old way for the day's start alone, and for its end alone, each turn it red.
- #2: custom_summary fails with "Copilot didn't finish the summary" when the connection ends before the hub's completion message, whether part of a summary had come or none. Test a_summary_that_breaks_off_isnt_a_summary (src/api/recaps_hub_tests.rs), over the local test server's WebSocket. Drill: without the check it turns red.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Meeting recaps lists the day the clocks go back around midnight, which was missing once a year in Chile, Cuba and Egypt. A custom summary whose connection breaks off now says that Copilot didn't finish it; before, the part that had come showed as the whole.
<!-- SECTION:FINAL_SUMMARY:END -->
