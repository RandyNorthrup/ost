---
id: TASK-1267
title: >-
  CI: actions/attest-sbom is deprecated; move the release's SBOM attestation to
  actions/attest
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T03:48:00Z'
updated_date: '2026-12-28T08:54:00Z'
labels:
  - ci
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The 0.6.9 release run (52038841873) warned: 'actions/attest-sbom has been deprecated, please use actions/attest instead'. Move release.yml's SBOM attestation to actions/attest and check whether the attestation's format, or the way users verify it (docs, verify-release.sh, pubcheck), changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 release.yml attests the SBOMs with actions/attest, pinned by sha
- [ ] #2 A release dry run shows no deprecation warning and the SBOM attestations verify with the documented command
- [x] #3 Docs and verify-release.sh state whether users verify differently, and how if so
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (branch task-1267-attest): release.yml's three SBOM attestations use actions/attest v4.2.2, pinned by sha. attest-sbom v4.1.0 only passed the same inputs on to actions/attest v4.1.0, so the statement stays what it was: predicate type https://cyclonedx.org/bom, one bundle each, signed the same way. Its own extra was a larger limit for a registry's response headers; OST pushes nothing to a registry.
Verifying doesn't change: SECURITY.md's command (gh attestation verify with --predicate-type https://cyclonedx.org/bom) and tools/verify-release.sh stay as they are; docs/security/cryptography.md names the new action.
actions/attest-build-provenance stays: it gives no warning.
<!-- SECTION:NOTES:END -->
