---
id: TASK-0526
title: >-
  OpenSSF silver: enforce coding standards for QML, C++, JavaScript, shell and
  Python in CI
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:45:00Z'
updated_date: '2026-12-04T06:27:00Z'
labels:
  - security
  - ci
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OpenSSF Best Practices silver `coding_standards_enforced` (MUST) is unmet: CONTRIBUTING.md names style guides for every language but CI only enforces Rust (rustfmt, Clippy).

Built so far: rustfmt and Clippy in ci.yml and `just check`; a textFormat lint for QML (TASK-0459, desktop/tests). No qmllint, clang-format, ESLint, shellcheck or ruff config or CI job exists.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CI runs qmllint (and qmlformat where practical) over desktop/qml and fails on new findings
- [x] #2 CI runs clang-format (and clang-tidy where practical) over desktop/src/*.cpp and *.h
- [x] #3 CI runs ESLint over the .mjs/.js in desktop/qml, desktop/src and desktop/tests
- [x] #4 CI runs shellcheck over every shell script and ruff over every Python tool
- [x] #5 Existing violations are fixed, or rules are configured to documented project standards; no rule is blanket-disabled
- [x] #6 just lint runs every linter locally; CONTRIBUTING.md's style table names the tool that checks each language
- [x] #7 docs/security/openssf-best-practices.md coding_standards_enforced row updated with the evidence
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure each linter on main (qmllint 6.10/6.11, clang-format/tidy, ESLint 10, ShellCheck, Ruff).
2. Fix real findings; configure rules with documented reasons; baseline only qmllint type-dependent and unqualified findings.
3. tools/lint/lint.sh and qmllint.py (baseline ratchet); CI Lint job in ubuntu:26.04; just lint targets.
4. CONTRIBUTING style table and the OpenSSF row.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- qmllint (Ubuntu 26.04 Qt 6.10.2) without the built com.ost.desktop types: 16,078 findings, 95% `unqualified` (outer ids read without required properties). Baseline per file and category in tools/lint/qmllint-baseline.json; CI fails on any increase; `just lint-qml-baseline` lowers it. A per-file comparison with origin/main showed no new finding from this change.
- Fixed rather than baselined: 5 duplicate ids (StoreView grp, SettingsView pill/appRow, FileActions prow, EventsView chipRow), MeetingForm `recurrenceChanged` bool shadowing the recurrence change signal (renamed recurrenceEdited; onRecurrenceChanged now runs), `meetingOptionsForTest` function shadowing its alias (removed; the harness uses the alias), 9 comma expressions (block bindings), `==` on url sources, 20 unused imports, a no-effect statement in HarnessTimers.
- qmllint 6.10 and 6.11 segfault on a `try` statement directly in a `switch` case followed by another case. Repro: `function f(k) { switch (k) { case "p": { try { k = 1 } catch (e) {} return true } case "c": return true } }` in an Item. Main.qml's link handler reads the personal account through a helper lambda instead.
- clang-tidy: bugprone, clang-analyzer, performance; off: easily-swappable-parameters, unhandled-exception-at-new (reasons in desktop/src/.clang-tidy). Clean with clang-tidy 21 (Ubuntu) and 22 (Arch). clang-format: Qt style, 120 columns; about 540 lines reformatted.
- ESLint 10.15 recommended; empty catch allowed; .pragma library top-levels are exports. ShellCheck 0.11 over every *.sh. Ruff 0.17.5 E,W,F,B,I,UP, 120 columns; per-file E501 only for data tables and SVG templates.
- qmlformat not run: it would rewrite most of 170k lines of QML with no finding fixed.
<!-- SECTION:NOTES:END -->
