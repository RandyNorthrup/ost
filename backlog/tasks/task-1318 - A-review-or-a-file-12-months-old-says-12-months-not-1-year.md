---
id: TASK-1318
title: A review or a file 12 months old says 12 months, not 1 year
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T16:11:00Z'
updated_date: '2026-12-27T18:38:00Z'
labels:
  - core
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Between day 345 and day 365 the reviews of an app and OneDrive's suggested files say 12 months, where Teams says 1 year: date-fns' formatDistanceStrict turns twelve rounded months into a year (relative_time in src/api/app_details.rs, distance_strict in src/api/cloud_attach.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 From 11 and a half months on both say 1 year
- [x] #2 A test of each fails without the change
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
relative_time (src/api/app_details.rs) and distance_strict (src/api/cloud_attach.rs) turn twelve rounded months into a year, as date-fns' formatDistanceStrict does. Tests: review_dates_read_as_date_fns_strict and suggestions_word_when_you_opened_them; both were red in a cloud run (2026-12-27) with the line taken out.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An app's reviews and OneDrive's suggested files say 1 year from day 345 on, where they said 12 months.
<!-- SECTION:FINAL_SUMMARY:END -->
