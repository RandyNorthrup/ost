---
id: TASK-0514
title: >-
  Supply chain and OpenSSF: Scorecard, SBOMs, SLSA provenance, dependency
  policy, Best Practices badge prep (review Q22)
status: In Progress
assignee:
  - '@claude-q22'
created_date: '2026-12-03T18:28:00Z'
updated_date: '2026-12-03T18:28:00Z'
labels:
  - security
  - ci
  - supply-chain
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make OST's supply chain as close to certified as open-source tooling allows (review batch Q22): an OpenSSF Scorecard workflow and fixes for what it reports, CycloneDX SBOMs for every release, the SLSA level of the existing build-provenance attestations documented with verification commands, cargo deny/audit as required checks with a documented update policy, and everything ready for the OpenSSF Best Practices (passing) badge. Repository settings (branch protection, required checks, immutable releases) and the badge registration need Randy's GitHub login and are listed for him, not changed.

Built so far (main 294dd1b9): every action already pinned by SHA with persist-credentials: false; CI's Dependency audit job runs cargo deny and cargo audit; CodeQL default setup; fuzz.yml; build-provenance attestations on every release file; SECURITY.md with private reporting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Scorecard workflow runs weekly and on pushes to main and publishes to code scanning; every finding it reports that the repository's files can fix is fixed
- [ ] #2 Every GitHub Action in every workflow is pinned by full commit SHA with a version comment, and every workflow and job has least-privilege token permissions
- [ ] #3 Dependabot is configured for cargo, GitHub Actions, npm and pip
- [ ] #4 Every release attaches CycloneDX SBOMs for ost-desktop, teams-cli and the AppImage's bundled system libraries, lists them in SHA256SUMS and attests them (build provenance and SBOM attestations)
- [ ] #5 SECURITY.md documents the SLSA build level of the attestations with verification commands, and the dependency update and advisory policy
- [ ] #6 cargo deny and cargo audit fail with clear messages and run on a schedule; the repo-settings change to make them required is listed for Randy
- [ ] #7 docs/security/openssf-best-practices.md maps every passing-level criterion to its evidence, and the gaps the repository can close are closed
- [ ] #8 A release.yml dry run on the branch produces, attaches and attests the SBOMs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Baseline Scorecard run (scorecard 5.7.0 CLI against main): fix Token-Permissions (prune-runs top-level actions: write), Pinned-Dependencies (fuzz.yml pipes the rustup installer into sh), Vulnerabilities (npm ws in the fluid-loader lockfile); add scorecard.yml.
2. Dependabot config (cargo, github-actions, npm, pip), grouped weekly.
3. release.yml: sbom job (cargo-cyclonedx pinned with SHA-256; bundled-libraries CycloneDX from BUNDLED-LIBRARIES.md), into SHA256SUMS, build-provenance and SBOM attestations, the attestation bundles attached as .intoto.jsonl (Signed-Releases); a dry-run attest input for testing.
4. Dependency audit: shared script with clear failure messages; a daily scheduled advisories workflow.
5. SECURITY.md: SLSA level and verification, SBOMs, dependency policy; CONTRIBUTING test policy; docs/security/openssf-best-practices.md; repo-settings list for Randy.
6. Dry run release.yml on the branch; PR; CI; Codex.
<!-- SECTION:PLAN:END -->
