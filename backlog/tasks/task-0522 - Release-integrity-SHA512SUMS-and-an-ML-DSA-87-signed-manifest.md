---
id: TASK-0522
title: 'Release integrity: SHA512SUMS and an ML-DSA-87 signed manifest'
status: In Progress
assignee:
  - '@claude-pqc'
created_date: '2026-12-04T03:13:00Z'
updated_date: '2026-12-04T04:44:00Z'
labels:
  - security
  - release
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add SHA512SUMS beside SHA256SUMS and sign it (and the CBOM) with a post-quantum ML-DSA-87 key held as the OST_RELEASE_MLDSA87_KEY secret; publish the signatures and public key with each release, with a verification script and docs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every release carries SHA512SUMS beside SHA256SUMS, listed and attested like the other files
- [ ] #2 release.yml signs SHA512SUMS and the CBOM with ML-DSA-87 from OST_RELEASE_MLDSA87_KEY and publishes the .sig files and the public key
- [ ] #3 A verification script and docs (openssl pkeyutl -verify, ML-DSA-87) verify a release's files; a branch dry run proves the signing and verification
- [x] #4 The public key and its SHA-256 fingerprint are committed and documented; the private key never leaves the secret store and its local backup
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. SHA512SUMS beside SHA256SUMS in release.yml
2. ML-DSA-87 key (approved by Randy via the coordinator): ~/coding/.secrets, repo secret OST_RELEASE_MLDSA87_KEY, public key in docs/security/keys
3. Signing step in a network-less Ubuntu 26.04 container; verify with tools/verify-release.sh before attaching
4. docs/security/release-signing.md, SECURITY.md
5. Branch dry run of release.yml to prove signing and verification
<!-- SECTION:PLAN:END -->
