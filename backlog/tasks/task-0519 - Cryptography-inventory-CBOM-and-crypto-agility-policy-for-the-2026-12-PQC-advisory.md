---
id: TASK-0519
title: >-
  Cryptography inventory (CBOM) and crypto-agility policy for the 2026-12 PQC
  advisory
status: Done
assignee:
  - '@claude-pqc'
created_date: '2026-12-04T03:13:00Z'
updated_date: '2026-12-04T06:56:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
NSA's 2026-12-02 advisory (CNSA 2.0, FIPS 203/204/205) asks organisations to inventory their cryptography. OST should show enterprise readiness: a human-readable inventory, a machine-readable CycloneDX 1.6 CBOM attached to releases, and a policy for choosing and replacing algorithms. Built so far: SBOMs (cargo-cyclonedx, bundled libraries) and Sigstore attestations in release.yml; no CBOM or crypto policy.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/security/cryptography.md lists every cryptographic use (algorithm, key size, library, platform, who controls it, quantum-vulnerable) with the advisory quoted where relied on
- [x] #2 A CycloneDX 1.6 CBOM with cryptographic-asset components is generated in release.yml and attached to releases beside the SBOMs, and validated in CI
- [x] #3 docs/security/crypto-agility.md states how algorithms are chosen, how OST follows Microsoft's PQC rollout, and the review cadence; linked from SECURITY.md and openssf-best-practices.md
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find the advisory's primary text (PP-26-4956, NSA press release, joint statement, EO 14412) and quote it
2. Inventory every crypto use in src/, desktop/, packaging and release.yml
3. Write docs/security/cryptography.md and a hand-curated CycloneDX 1.6 CBOM (docs/security/cbom.cdx.json); validate against the official 1.6 schema
4. tools/ci/check-cbom.sh in CI (Dependency audit job) and release.yml (stamped copy attached as ost-<v>.cbom.cdx.json)
5. docs/security/crypto-agility.md; link from SECURITY.md and openssf-best-practices.md
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cryptography inventory and policy for NSA PP-26-4956 (PR #220).

- docs/security/cryptography.md lists every cryptographic use with its algorithm, size, library and platform, who controls it (OST, Microsoft, the platform, GitHub or the distribution) and whether it is quantum-vulnerable.
  - It quotes the advisory, the press release, the joint statement and EO 14412 from their primary texts: the Internet Archive's copies of media.defense.gov and nsa.gov, and the whitehouse.gov print of the Federal Register.
- docs/security/cbom.cdx.json is a CycloneDX 1.6 CBOM with 41 cryptographic-asset components (algorithms, protocols, keys and the certificate). It validates against the official 1.6 schema.
- tools/ci/check-cbom.sh checks the CBOM in two places:
  - in CI, in the Dependency audit job;
  - in release.yml, which attaches a stamped `ost-<v>.cbom.cdx.json` beside the SBOMs and signs it (TASK-0522).
- docs/security/crypto-agility.md says how algorithms are chosen and how OST follows Microsoft's PQC rollout with `teams-cli tls-check`. It sets monthly, per-release and quarterly reviews. SECURITY.md and openssf-best-practices.md link to it.
<!-- SECTION:FINAL_SUMMARY:END -->
