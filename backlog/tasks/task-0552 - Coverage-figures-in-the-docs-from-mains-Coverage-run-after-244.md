---
id: TASK-0552
title: 'Coverage figures in the docs from main''s Coverage run after #244'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-05T09:12:00Z'
updated_date: '2026-12-05T09:13:00Z'
labels:
  - docs
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
docs/testing/coverage.md, CONTRIBUTING.md and docs/security/openssf-best-practices.md quote 87.93% / 75.28% from #244's PR run 47480550148; main's run 47500796279 after the merge reports 87.92% / 75.27%.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The three documents quote 87.92% / 75.27% from run 47500796279 as the current figures, with the earlier run kept in coverage.md's history
- [x] #2 bestpractices.dev's test_statement_coverage80 answer matches
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Main's Coverage run 47500796279 (head c68981dc, after #244 merged) reports 87.92% (19,509 of 161,531 lines missed) with COVERAGE_IGNORE's files left out and 75.27% (47,726 of 193,019) with nothing left out, from its coverage-lcov artifact's summary.txt and summary-all.txt TOTAL lines; the 31,488 left-out lines are backend_qobject.rs (23,005), 14 calling files (7,951) and 6 desktop files (532). coverage.md keeps #244's PR run 47480550148 as a history row and adds main's run; CONTRIBUTING.md and the OpenSSF page (test_most, test_statement_coverage80, test_statement_coverage90, the gaps table) quote main's figures. bestpractices.dev's test_statement_coverage80 and test_most answers updated to the same run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The docs and the OpenSSF form quote main's Coverage run 47500796279: 87.92% of the lines that can run in CI, 75.27% of all.
<!-- SECTION:FINAL_SUMMARY:END -->
