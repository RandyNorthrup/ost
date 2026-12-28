---
id: TASK-1404
title: >-
  Meeting recaps: the day the clocks go back at midnight is missing, and a
  custom summary that broke off shows as whole
status: In Progress
assignee:
  - '@tests-agent'
created_date: '2026-12-28T11:40:00Z'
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
- [ ] #1 A day whose start or end comes twice is listed, from its first start to its first end
- [ ] #2 A summary whose connection ends before the hub completes it is an error, not a summary
<!-- AC:END -->
