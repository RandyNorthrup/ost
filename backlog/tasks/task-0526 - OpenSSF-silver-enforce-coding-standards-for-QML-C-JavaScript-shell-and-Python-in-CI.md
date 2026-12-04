---
id: TASK-0526
title: >-
  OpenSSF silver: enforce coding standards for QML, C++, JavaScript, shell and
  Python in CI
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:45:00Z'
updated_date: '2026-12-04T05:46:00Z'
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
- [ ] #1 CI runs qmllint (and qmlformat where practical) over desktop/qml and fails on new findings
- [ ] #2 CI runs clang-format (and clang-tidy where practical) over desktop/src/*.cpp and *.h
- [ ] #3 CI runs ESLint over the .mjs/.js in desktop/qml, desktop/src and desktop/tests
- [ ] #4 CI runs shellcheck over every shell script and ruff over every Python tool
- [ ] #5 Existing violations are fixed, or rules are configured to documented project standards; no rule is blanket-disabled
- [ ] #6 just lint runs every linter locally; CONTRIBUTING.md's style table names the tool that checks each language
- [ ] #7 docs/security/openssf-best-practices.md coding_standards_enforced row updated with the evidence
<!-- AC:END -->
