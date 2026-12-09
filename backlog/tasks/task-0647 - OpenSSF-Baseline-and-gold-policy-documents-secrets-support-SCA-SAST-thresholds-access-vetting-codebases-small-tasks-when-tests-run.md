---
id: TASK-0647
title: >-
  OpenSSF Baseline and gold: policy documents (secrets, support, SCA/SAST
  thresholds, access vetting, codebases, small tasks, when tests run)
status: Done
assignee:
  - '@openssf-badge'
created_date: '2026-12-09T02:55:00Z'
updated_date: '2026-12-09T07:35:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy 2026-12-09: get as close to gold as honestly possible. The badge form's 64 OSPS Baseline controls are unanswered (0%) and several gold criteria lack evidence. Built so far: SECURITY.md (reporting, supported versions, SBOMs, dependency policy, verifying downloads), GOVERNANCE.md (roles, 2FA, continuity), CONTRIBUTING.md (build, test, code review, DCO), threat model, assurance case, docs/security/openssf-best-practices.md (passing/silver/gold map). Missing: a secrets and credentials policy (OSPS-BR-07.02), the support scope and end of security updates (DO-04.01, DO-05.01), remediation thresholds for SCA and SAST findings (VM-05.01, VM-05.02, VM-06.01), a vetting policy before escalated access (GV-04.01), the list of codebases (QA-04.01), the list of people with access to sensitive resources (GV-01.01), when and how tests run (QA-06.02), small tasks for newcomers (gold small_tasks), and a Baseline map in openssf-best-practices.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/security/secrets.md documents how secrets and credentials are stored, who can access them and how they are rotated
- [x] #2 SECURITY.md states the support scope and when a release stops receiving security fixes
- [x] #3 SECURITY.md defines remediation thresholds and process for SCA (vulnerabilities and licences) and SAST findings, including before a release
- [x] #4 GOVERNANCE.md has a vetting policy before escalated permissions, the list of people with access to sensitive resources, and the list of codebases
- [x] #5 CONTRIBUTING.md says when and how each test suite runs and points newcomers to labelled small tasks
- [x] #6 docs/security/openssf-best-practices.md maps every OSPS Baseline control to its evidence or says why it is not met
- [x] #7 CI fails a pull request with a commit that has no Developer Certificate of Origin sign-off by its author (commits from before the check exempt)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inventory each Baseline control against the repository. 2. Write docs/security/secrets.md. 3. SECURITY.md: support scope, SCA/SAST thresholds. 4. GOVERNANCE.md: access list, vetting, codebases; correct the continuity note on keys. 5. CONTRIBUTING.md: when tests run, small tasks. 6. Baseline map in openssf-best-practices.md. 7. Label real small tasks as good first issue on GitHub.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Inventoried all 64 Baseline controls against the repository (map in docs/security/openssf-best-practices.md).
- Probed Teams relay worldaz.relay.teams.microsoft.com:3478 on 2026-12-08: no RFC 8489 PASSWORD-ALGORITHMS, so crypto_weaknesses stays unmet and silver stays at 98%.
- vfx model verified byte for byte against OpenCV Zoo; hash recorded in vfx/NOTICE.md (OSPS-QA-05.02).
- Randy approved (via coordinator) the DCO check and the main branch rules; the coordinator applied the rules 2026-12-09 (ten required checks, PR required, code scanning ruleset 29073804).
- Created good-first-issue issues #321, #322, #323 (small_tasks).

- agy review 1 (9786fd16), all four fixed: Dependabot sign-offs (bot accounts sign off under their name with another address) are accepted by name; the committer-date cutoff is gone (it could be bypassed with a backdated date, and base..head never includes main anyway); GOVERNANCE/SECURITY now list the three vendored crates (qt-build-utils too); secrets.md says where Sigstore attestations can also be made (attest_dry_run, backfill).

- agy review 2 (8a9014ce), both fixed: check-dco.sh assigns git rev-list's output before the loop, so a bad range fails (exit 128) instead of checking nothing; the Dependency audit now also runs npm audit on the Loop host's bundled npm packages (desktop/vendor/fluid-loader, the only npm code that ships; clean today), and SECURITY.md says exactly what the audit covers and that Dependabot covers what never ships.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Evidence and policies for the OpenSSF Best Practices form (project 17461): the OSPS Baseline controls and the gold criteria that lacked evidence.

- docs/security/secrets.md: the project's secrets, where they live, who can use them, rotation.
- SECURITY.md: support lifecycle (no LTS; a release is supported until the next); remediation thresholds for dependency and CodeQL findings; the Dependency audit now also runs npm audit on the shipped Loop host bundle.
- GOVERNANCE.md: access to sensitive resources, vetting before granting access, codebases; continuity note corrected (ML-DSA key).
- CONTRIBUTING.md: when each suite runs, small tasks for newcomers (#321-#323), every commit signed off.
- CI: DCO job (tools/ci/check-dco.sh) on pull requests; bots match by name; a bad range fails.
- vfx/NOTICE.md: the bundled model's SHA-256 (identical to OpenCV Zoo's).
- openssf-best-practices.md: every Baseline control mapped; crypto_weaknesses re-checked against Teams' relay (still MD5).

Checks: CI green (one unrelated net-guard harness segfault on the first run, recorded as TASK-0651 by the coordinator, rerun passed); agy clean on b2bdb34c after two rounds of fixes.
<!-- SECTION:FINAL_SUMMARY:END -->
