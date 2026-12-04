---
id: TASK-0517
title: >-
  OpenSSF Best Practices badge: silver and gold gap list, governance, roadmap,
  coverage report, badge registration
status: In Progress
assignee:
  - '@claude-openssf'
created_date: '2026-12-04T02:43:00Z'
updated_date: '2026-12-04T02:59:00Z'
labels:
  - security
  - docs
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy asked for the highest OpenSSF Best Practices badge OST qualifies for. Built so far: TASK-0514 mapped every passing criterion to evidence (docs/security/openssf-best-practices.md). This task adds the silver and gold criteria, closes what a repository change can close (governance, roles, access continuity, roadmap, DCO, accessibility and internationalisation notes, code review standards, assurance case, coverage report in CI) and registers the project on bestpractices.dev.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/security/openssf-best-practices.md maps every passing, silver and gold criterion to evidence or says why it isn't met
- [ ] #2 GOVERNANCE.md documents the governance model, roles, decisions, how maintainers are added, access continuity and the 2FA requirement
- [ ] #3 ROADMAP.md states what OST intends to do and not do over the next year
- [ ] #4 CI publishes a statement-coverage report for the Rust code, and the coverage target is documented
- [ ] #5 The project is registered on bestpractices.dev with every criterion the evidence settles answered, and the README links its badge
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the silver and gold criteria (criteria.yml, en.yml) and decide honestly which OST meets
2. Close the repository gaps: GOVERNANCE.md, ROADMAP.md, DCO and code review in CONTRIBUTING.md, accessibility and i18n notes, assurance case, coverage workflow and target, install-user.sh PREFIX/DESTDIR
3. Extend docs/security/openssf-best-practices.md to passing, silver and gold
4. Register on bestpractices.dev, answer passing, then silver where the evidence is on main; the rest after the PR merges
5. README badge
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Measured Rust unit-test coverage with cargo-llvm-cov on linuxlt (teams-cli, ost-desktop, ost-vfx; audio, video, screencast features): lines 51.55%, regions 51.83%, functions 49.01%. All tests passed.
- Registered bestpractices.dev project 17461; passing badge earned 2026-12-03. Silver answers saved for everything whose evidence is on main; the rest wait for this PR.
- Silver blockers: coverage 80%, coding_standards_enforced (QML/C++/JS), build_repeatable (unverified), input_validation (open risk register items), crypto_weaknesses (MD5/HMAC-SHA1 required by Teams media protocols).
- Gold also needs a second maintainer, two-person review, per-file copyright/SPDX lines, small-task labels.
<!-- SECTION:NOTES:END -->
