---
id: TASK-1267
title: >-
  CI: actions/attest-sbom is deprecated; move the release's SBOM attestation to
  actions/attest
status: To Do
assignee: []
created_date: '2026-12-27T03:48:00Z'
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
- [ ] #1 release.yml attests the SBOMs with actions/attest, pinned by sha
- [ ] #2 A release dry run shows no deprecation warning and the SBOM attestations verify with the documented command
- [ ] #3 Docs and verify-release.sh state whether users verify differently, and how if so
<!-- AC:END -->
