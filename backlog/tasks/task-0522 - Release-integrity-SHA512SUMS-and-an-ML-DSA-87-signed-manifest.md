---
id: TASK-0522
title: 'Release integrity: SHA512SUMS and an ML-DSA-87 signed manifest'
status: Done
assignee:
  - '@claude-pqc'
created_date: '2026-12-04T03:13:00Z'
updated_date: '2026-12-04T06:56:00Z'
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
- [x] #2 release.yml signs SHA512SUMS and the CBOM with ML-DSA-87 from OST_RELEASE_MLDSA87_KEY and publishes the .sig files and the public key
- [x] #3 A verification script and docs (openssl pkeyutl -verify, ML-DSA-87) verify a release's files; a branch dry run proves the signing and verification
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Branch dry run 47273534834 (release.yml on this branch): every package built; the release job signed SHA512SUMS and ost-0.4.2-dryrun32.cbom.cdx.json in Ubuntu 26.04 (OpenSSL 3.5.5), and verify-release.sh passed: key fingerprint dec8d6e1..., both signatures verified (ML-DSA-87), 18 files match SHA512SUMS. The first dry run (47265625557) found the openSUSE link failure (SSL_group_to_name), fixed before this one.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Release integrity with a post-quantum signature (PR #220).

- release.yml now publishes SHA512SUMS beside SHA256SUMS.
- It signs SHA512SUMS and the CBOM with ML-DSA-87:
  - The signing runs in a network-less Ubuntu 26.04 container (OpenSSL 3.5).
  - tools/verify-release.sh checks the signatures before anything is attached.
  - The public key is attached to the release.
  - A release fails without the key. A dry run only warns.
- The key was approved by Randy and relayed by the coordinator:
  - Private key: `~/coding/.secrets/ost-release-mldsa87.pem` (mode 600).
  - Repository secret: `OST_RELEASE_MLDSA87_KEY`.
  - Public key: `docs/security/keys/ost-release-mldsa87.pub.pem`.
  - Fingerprint (SHA-256 of the DER SPKI): `dec8d6e10c462bd18e7ad2dc7c0d0c4dd1fc56a41af4c9d377ff8a5b9aa36088`.
  - A creds.md section records the key's details.
- docs/security/release-signing.md covers verifying, rotating and revoking the key. SECURITY.md is updated too.
<!-- SECTION:FINAL_SUMMARY:END -->
