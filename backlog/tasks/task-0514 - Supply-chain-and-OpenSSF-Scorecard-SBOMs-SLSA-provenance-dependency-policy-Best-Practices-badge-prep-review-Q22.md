---
id: TASK-0514
title: >-
  Supply chain and OpenSSF: Scorecard, SBOMs, SLSA provenance, dependency
  policy, Best Practices badge prep (review Q22)
status: In Progress
assignee:
  - '@claude-q22'
created_date: '2026-12-03T18:28:00Z'
updated_date: '2026-12-03T20:03:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Baseline: OpenSSF Scorecard 5.7.0 (CLI, against main 294dd1b9, 2026-12-03): 5.8/10. Branch-Protection 3, CII-Best-Practices 0, Code-Review 0, Contributors 6, Maintained 0 (repo < 90 days), Packaging -1, Pinned-Dependencies 9 (fuzz.yml pipes sh.rustup.rs into sh), Signed-Releases 0, Token-Permissions 0 (prune-runs.yml top-level actions: write), Vulnerabilities 6 (ws GHSA-37g9-w4hg-h9qr in the fluid-loader lock; 3 accepted zbus "unmaintained" notices); everything else 10.
- Already on main before this task: every action pinned by SHA with a version comment; persist-credentials: false on every checkout; least-privilege top-level permissions except prune-runs; Dependency audit job (cargo deny + cargo audit); CodeQL default setup (actions, c-cpp, js/ts, python, rust); fuzz.yml; private vulnerability reporting, Dependabot alerts and security updates, secret scanning with push protection.
- Fixed: prune-runs permissions to job level; fuzz.yml pinned rustup-init 1.29.3 with SHA-256; ws override to 8.23.0 (npm ci + build: fluid-loader.js byte-for-byte unchanged; licence list and desktop notices updated; notices --check passes). scorecard --local on the branch: Token-Permissions 10, Pinned-Dependencies 10, Dangerous-Workflow 10, Dependency-Update-Tool 10.
- Dangerous workflow review: no pull_request_target; every untrusted value (inputs, PR fields) reaches scripts through env only.
- Dependabot: cargo (/ weekly, /fuzz monthly), github-actions weekly, npm (fluid-loader) weekly, pip (flatpak generator) monthly; grouped minor/patch; cooldown 7 days.
- SBOMs: sbom job in release.yml (cargo-cyclonedx 0.5.10 pinned + SHA-256; desktop/packaging/sbom-bundled-libraries.mjs with node tests). release job: SBOMs in SHA256SUMS, build provenance over dist/*, three attest-sbom attestations (ost-desktop crates, teams-cli crates, bundled libraries), bundles attached as ost-<version>.intoto.jsonl (Scorecard counts .intoto.jsonl as provenance). attest_dry_run input lets a branch dry run test the attestation steps.
- SLSA: actions/attest-build-provenance gives SLSA v1.0 provenance, Build L2 (hosted runners, Sigstore-signed, but signing in the same workflow as the build); L3 needs a reusable build+sign workflow. Documented in SECURITY.md with verification commands.
- Dependency policy: tools/ci/dependency-audit.sh (deny per category + audit + accepted advisories' review dates) used by CI's Dependency audit job and the new daily Advisories workflow. Red drill: a review date set to 2026-11-01 fails with "accepted advisory overdue" and the fix-it message; restored.
- Q23's sanitizers.yml (origin/task-0509-memory-safety) already pins its actions by SHA, sets persist-credentials: false and top-level permissions; nothing to change here.

- After #196 merged sanitizers.yml: its actions were already pinned by SHA (persist-credentials: false, top-level contents: read), but it piped sh.rustup.rs into sh (Scorecard Pinned-Dependencies 9 again); now the same pinned rustup-init with SHA-256 as fuzz.yml, and matrix.mode reaches the script through env. scorecard --local on the rebased branch: Token-Permissions 10, Pinned-Dependencies 10, Dangerous-Workflow 10.
- Codex (PR #201): teams-cli's SBOM is now resolved in a copy whose workspace is only teams-cli (ost-desktop's video/screencast features were unified into it: 496 -> 420 components, no openh264/ost-vfx), with a check; the release job creates a missing release as a draft, uploads, then publishes (immutable releases). The sbom job's crates step and checks were run locally from release.yml with the pinned cargo-cyclonedx.
<!-- SECTION:NOTES:END -->
