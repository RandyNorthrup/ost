---
id: TASK-1273
title: 'CI: skip the heavy jobs a pull request''s paths can''t affect'
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T04:23:00Z'
updated_date: '2026-12-27T14:46:00Z'
labels:
  - ci
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A backlog-only pull request runs all of CI's 134 machine minutes, and a QML-only one runs Clippy. The changes job classifies the pull request's whole diff against its base (tools/ci/ci_paths.py, the base's copy) and the heavy jobs run only where the classifier says their files changed. Coordinator's conditions (2026-12-27): CodeQL untouched; a PR can't talk itself out of its checks; files tests read count as code; QML-only keeps Build and test and the 26.10 package; main and pushes run everything.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CodeQL's workflow is unchanged: all five languages on every pull request
- [x] #2 A pull request that changes .github/**, tools/ci/ci_paths.py or its fixtures runs every job; an unknown path, an empty list or a classifier error runs every job; CI classifies with the base's copy of ci_paths.py, never the pull request's (no copy on the base: every job)
- [x] #3 Every file a Rust, Node or Python test reads outside its own folder counts as code for Build and test, and a test fails when a new read path isn't covered
- [x] #4 A QML-only pull request runs Build and test, Lint and the Ubuntu 26.10 package and skips only Clippy and the dependency audit
- [x] #5 Pushes (main, tags) and dispatches run every job
- [x] #6 A skipped job counts as passed (synchronize shortcut, merge gate) only where the changes job's outputs say it was skipped; a job skipped for another reason counts as not passed
- [x] #7 Drills: a .rs file added to a QML-only list makes Clippy run; a classifier answering docs-only for everything makes its test red
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. tools/ci/ci_paths.py: rules, first match wins, union of flags; unknown/empty/error = every flag
2. Fixtures: the last 80 merged PRs' files; tests for the rules, the fixtures, ci.yml's job ifs and named files, and the files tests read
3. ci.yml changes job: classify HEAD^1..HEAD with the base's copy; per-job ifs; the synchronize shortcut counts a skipped job only where the base's classifier says it skips
4. Drills on copies; docs; checks
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Five flags: code (Lint, Format, JavaScript tests, userns), rust (Clippy), audit (Dependency audit), app (release-harness-off, Ubuntu 26.10), buildtest (Build and test).
- 80 merged PRs (#1020-#1107): 41 run everything, 19 skip Clippy and the audit (QML), 14 run nothing heavy (docs/backlog), 5 run only Lint/Format/JS (tools/lint, tools/dev), 1 only the code jobs and Build and test (desktop/tests).
- Test reads found by the scan: 181 (test file, path) pairs; outside desktop/qml, desktop/src, desktop/assets and src the documents are CHANGELOG.md (new TEST_READS rule), README.md, desktop/THIRD-PARTY-NOTICES.md, docs/help, docs/security/{policy.example,vex/*}.json (already every flag).
- Simulated the changes step on scratch repos (14 cases: new QML/docs/Rust PRs, a PR rewriting the classifier, base without one, a broken base copy, push, and the synchronize shortcut with skipped/failed/other-base previous heads): all as intended.
- Drills (a) a .rs file in QML-only fixture #1064: rust=true, golden test red; (b) rule_for answering documents: 10 of 15 tests red; (c) a new Node test reading docs/GUIDs.md: the read test red. Each restored, git diff empty.
- AC #6's merge-gate half is the coordinator's merge_pr.sh: rule handed over separately.

Built so far (#1120): CI runs only the heavy jobs a change can affect, with its tests and drills.

#6, 2026-12-27: the merge gate (merge_pr.sh) has judged pull requests with skipped jobs. #1118 changed documents only: all nine heavy jobs skipped. #1143 changed QML: only Clippy and the dependency audit skipped. Main's ci_paths.py gives exactly those flags for the two diffs, which is what the gate asks; both were merged through it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CI runs only the heavy jobs a pull request's paths can affect (#1120).

- tools/ci/ci_paths.py (the base's copy, never the PR's) classifies the PR's whole diff into code/rust/audit/buildtest/app; each heavy job runs on its flag. Pushes, .github/**, the classifier and its fixtures, unknown paths, an empty list or a classifier fault run everything. CodeQL unchanged.
- Documents-only changes run no heavy job; their own checks (task refs, changelog fragments, SPDX headers) run in "Changed files".
- Tests: the last 80 merged PRs as fixtures, every job's if and named files, a scan of the files tests read outside their folder (181), the documents' checks; four drills red.
- The merge gate (merge_pr.sh d30e8ce42a23, test_merge_pr.sh afa154695d53) classifies with main's copy and accepts a skipped job only where the flag says so.
<!-- SECTION:FINAL_SUMMARY:END -->
