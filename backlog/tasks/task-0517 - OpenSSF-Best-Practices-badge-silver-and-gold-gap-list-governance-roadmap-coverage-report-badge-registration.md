---
id: TASK-0517
title: >-
  OpenSSF Best Practices badge: silver and gold gap list, governance, roadmap,
  coverage report, badge registration
status: Done
assignee:
  - '@claude-openssf'
created_date: '2026-12-04T02:43:00Z'
updated_date: '2026-12-04T05:27:00Z'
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
- [x] #1 docs/security/openssf-best-practices.md maps every passing, silver and gold criterion to evidence or says why it isn't met
- [x] #2 GOVERNANCE.md documents the governance model, roles, decisions, how maintainers are added, access continuity and the 2FA requirement
- [x] #3 ROADMAP.md states what OST intends to do and not do over the next year
- [x] #4 CI publishes a statement-coverage report for the Rust code, and the coverage target is documented
- [x] #5 The project is registered on bestpractices.dev with every criterion the evidence settles answered, and the README links its badge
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

- CI coverage run (0dcffdff): lines 51.48%, regions 51.74%. The first CI run showed 61.85% because the report step without the package list left out ost-desktop; fixed.
- PR #215. AC 5 finishes after the merge: the silver rows whose evidence is in this PR get answered on bestpractices.dev then.

- 2026-12-03, after PR #215 merged: answered the silver rows it was waiting for on bestpractices.dev (governance, roles_responsibilities, access_continuity, documentation_roadmap, dco, coding_standards, accessibility_best_practices, installation_standard_variables, assurance_case, documentation_achievements), each with its evidence URL on main from docs/security/openssf-best-practices.md, and saved.
- Gold, with Randy's answers: secure_2FA Met (his GitHub 2FA is an authenticator app; GOVERNANCE.md requires a cryptographic factor); contributors_unassociated Met (Randy Northrup and Mark Ruvald Pedersen have no affiliation; Mark: 28 commits, about 29,000 lines in February 2026). security_review Unmet: the criterion's details require human review to find problems tools can't; the December 2026 review was an independent AI review (Google Antigravity CLI, Gemini) whose findings were verified against the code and fixed in PRs #159-#213, with the threat model updated. The justification says exactly that.
- external_dependencies (URL required) and dynamic_analysis_unsafe (no justification) were Met but counted incomplete: added justifications with URLs. external_dependencies: Cargo.lock, debian/control, the rpm spec; release.yml's CycloneDX SBOMs start after v0.4.2 (v0.4.2 has none). dynamic_analysis_unsafe: sanitizers.yml (ASan + UBSan over the tests and C/C++, Miri over the pure-Rust modules) weekly, first run on main passed 2026-12-03; fuzz.yml under ASan weekly (first scheduled run still pending); fuzz regressions from development.
- docs/security/openssf-best-practices.md: security_review now No with the human-review reason, the gap table lists it, the two confirmed gold rows say so, and the SBOM wording matches the releases.
- Result: silver 91%, gold 30%.
- Still incomplete on silver: the MUST rows that are not met (80% coverage, coding_standards_enforced, build_repeatable, input_validation, crypto_weaknesses).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OpenSSF Best Practices: passing badge earned (bestpractices.dev project 17461); silver and gold mapped, and their gaps closed where a repository change can close them.

Changes:
- GOVERNANCE.md (model, roles, decisions, new maintainers, 2FA, continuity) and ROADMAP.md.
- CONTRIBUTING.md: style guides per language, the 80% coverage target, code review requirements, DCO.
- docs/security/assurance-case.md and docs/accessibility-and-i18n.md; SECURITY.md lists the assurance case.
- .github/workflows/coverage.yml: cargo-llvm-cov statement coverage report (51.5% of lines today).
- install-user.sh honours PREFIX and DESTDIR.
- docs/security/openssf-best-practices.md covers passing, silver and gold with evidence or the reason each is unmet, plus a gap table.
- README: the Best Practices badge, governance and roadmap links.

Silver blockers left: 80% coverage, QML/C++/JS style enforcement, verified repeatable builds, open input-validation items, protocol-mandated MD5/HMAC-SHA1. Gold also needs a second maintainer, two-person review, per-file copyright/SPDX lines and newcomer task labels.
<!-- SECTION:FINAL_SUMMARY:END -->
