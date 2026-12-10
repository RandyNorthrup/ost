---
id: TASK-0656
title: >-
  qmllint: catch files whose analysis qmllint silently cuts short, and fix the
  ones that are
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-10T00:22:00Z'
updated_date: '2026-12-10T00:24:00Z'
labels:
  - lint
  - qml
  - ci
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt 6.10/6.11's qmllint stops analysing a QML file part-way, yet exits 0 with "success": true and no message, when its lint-only code generator rejects the file: a let, const or catch (e) in a function nested inside a QML function or binding (an arrow callback, a function expression) is visited twice and taken for a second declaration ("Identifier x has already been declared"). The error is dropped (QQmlJSLinter::lintFile ignores qCompileQmlFile's result), and the type analysis of that object and every object after it is skipped. So some desktop/qml files were effectively unlinted: PeoplePane.qml reported 0 findings, and new findings in such files never failed CI. Found by another agent (PeoplePane's nested(), a LobbyToast reproduction).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tools/lint/qmllint.py fails CI for a file whose analysis was cut short (a canary finding is missing), unless the file is on a documented allow-list that only shrinks
- [ ] #2 A test covers the detection with the real qmllint (a cut-short file and a whole one)
- [ ] #3 Every desktop/qml file that hit it is inventoried, and its triggering constructs rewritten to an equivalent form qmllint analyses, with no behaviour change
- [ ] #4 The findings this uncovers are recorded in the baseline with --update in CI's container and called out in the PR as pre-existing hidden debt, not fixed here
- [ ] #5 An upstream Qt bug report draft is written (not filed)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reduce the trigger to a minimal QML file; find whether qmllint signals it (exit code, JSON, stderr, categories) and why (Qt sources, gdb).
2. Wrapper: lint every file with a canary finding appended to its root object, in a hard-linked scratch copy of its directory; a missing canary = cut short = CI failure unless on CUT_SHORT_ALLOWED (only shrinks). Unit tests with the real qmllint, run from lint.sh.
3. Inventory with qmllint 6.10.2 on linuxlt; locate every trigger with gdb on Codegen::throwSyntaxError.
4. Rewrite each nested let/const as var (or an equivalent form where block scoping matters), checked site by site.
5. --update the baseline for the affected files only, with 6.10.2 (CI's Qt); CI confirms no file above or below.
6. Upstream report draft; PR; agy; DRY line.
<!-- SECTION:PLAN:END -->
