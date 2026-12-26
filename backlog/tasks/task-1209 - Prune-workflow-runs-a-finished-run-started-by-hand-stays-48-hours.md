---
id: TASK-1209
title: 'Prune workflow runs: a finished run started by hand stays 48 hours'
status: Done
assignee:
  - '@ci'
created_date: '2026-12-26T11:40:00Z'
updated_date: '2026-12-26T11:46:00Z'
labels: []
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The hourly Prune workflow runs (.github/workflows/prune-runs.yml) deleted TASK-0948's base Reproducible run (51919031573, started by hand on a branch with no open pull request) at its next pass after it finished, before its result was read: a workflow_dispatch run on a branch that isn't main and has no open pull request counts as not live, whatever its result, and only agent builds (3 h) and passing Coverage runs (48 h) were spared. A run started by hand is started to be read.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A completed workflow_dispatch run of any workflow on any branch stays 48 hours after it was created, whatever its conclusion except cancelled
- [x] #2 Inside those 48 hours an older dispatch run on the same branch is kept too (a base run and its drill can share a branch)
- [x] #3 The selection is a script of its own with a unit test run by the lint, red without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Move the selection out of prune-runs.yml into tools/ci/prune_runs.py, unchanged.
2. Keep a completed workflow_dispatch run (not cancelled) for 48 h, superseded or not.
3. Tests for both, run by lint.sh, red without the rule.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The selection that was a heredoc in prune-runs.yml is now tools/ci/prune_runs.py (open-prs.tsv and merged-heads.txt as arguments, runs.tsv on stdin, the ids to delete on stdout, the count on stderr); the workflow checks the repository out (persist-credentials: false) and runs it. Unchanged otherwise, line for line.
- New rule: a completed workflow_dispatch run, any workflow, any branch, any conclusion but cancelled, is kept while it is younger than 48 hours, superseded or not (checked after the cancelled test, before the newest-per-branch test).
- tools/ci/test_prune_runs.py (14 tests, run by lint.sh's py part): 7 for runs started by hand, 6 for what the selection did before (Release, still going, main's newest, an open PR's earlier passing run, a merged PR's head, Coverage, agent builds), and the command itself (stdin TSV to ids). Without the new rule 5 of them fail (the 4 that keep a dispatch run and the command test); with it all pass.
- Why: TASK-0948's base Reproducible run 51919031573 (dispatched 2026-12-26 08:01 UTC on a branch with no open PR) was deleted by the next prune pass after it finished, before its result was read.

- PR #1046 finishes it: the job also asks for contents: read for its checkout.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Prune workflow runs no longer deletes a finished run started by hand before anyone reads it: a completed workflow_dispatch run (any workflow, any branch, any conclusion but cancelled) stays 48 hours, superseded or not.

Changes:
- The selection moves from prune-runs.yml's heredoc into tools/ci/prune_runs.py, otherwise unchanged; the job checks the repository out (contents: read, persist-credentials: false) and runs it.
- tools/ci/test_prune_runs.py, run by lint.sh py: 14 tests, 5 of them red without the new rule.

PR #1046.
<!-- SECTION:FINAL_SUMMARY:END -->
