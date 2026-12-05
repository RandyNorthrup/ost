---
id: TASK-0553
title: 'QML coverage trial: qoverage on desktop/qml under CI''s QML checks'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-05T09:42:00Z'
updated_date: '2026-12-05T09:43:00Z'
labels:
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy asked whether QML coverage can be measured. The only maintained FLOSS tool is qoverage (GPL-3.0, pre-alpha, line coverage only). Try it on desktop/qml (362 files, ~172k lines) against the QML that CI's automated checks run (the startup guard and the video tile test), and either report a trustworthy figure next to the Rust ones or document, with evidence, why it isn't one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 qoverage is run on all of desktop/qml under CI's QML checks, with the steps written down so the run can be repeated
- [x] #2 docs/testing/coverage.md has a QML section: the result, the tool's gaps as measured on OST's QML, and whether the figure can be quoted
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. qoverage on a copy of desktop/qml (linuxlt, Qt 6.10, test-harness build loading QML from the copy via OST_QML_DIR).
2. Run CI's QML checks (startup guard, video tile test) instrumented; collect.
3. Judge accuracy; write the QML section of docs/testing/coverage.md either way.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- qoverage 0.1.14 as released: 68/362 files fail to parse (102,222 lines, 59%). qmldom's AST dump leaves string, regex and template literals unescaped (QTBUG-116618), and qoverage's workaround misses most of those cases. Without --qmldom it also searches for qmldom for minutes.
- A local stricter escape (not upstreamed) makes all 362 parse. But 19 instrumented files are then invalid QML (62,484 lines, 36%), Main.qml among them, because the rewrite breaks expression-bodied arrow functions; the app doesn't start.
- With those 19 files left uninstrumented, CI's startup and video checks pass. 8.47% of tracked lines ran (5,711/67,405 in 343 files). Arrow-function signal handlers (1,536) are untracked. Startup is 49.6 s, against 14.9 s for plain QML from a folder and 1.4 s compiled in.
- Verdict: no trustworthy figure. Documented with the evidence and the steps to repeat; no CI job. test_most stays unmet.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
qoverage, the only maintained FLOSS QML coverage tool, was tried on desktop/qml under CI's QML checks. It can't measure OST's QML reliably, so no QML figure is quoted.

docs/testing/coverage.md gets a QML section: what was run, the result of each step with numbers, the tool's gaps as measured on OST's QML, the other tools, and how to repeat the trial. The Rust figures are untouched.
<!-- SECTION:FINAL_SUMMARY:END -->
