---
id: TASK-0840
title: >-
  release-signing.md: v0.6.0 is the first signed release tag (there is no
  v0.5.1)
status: To Do
assignee: []
created_date: '2026-12-15T18:00:00Z'
labels:
  - docs
  - release
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
docs/security/release-signing.md (Signed tags) says release tags 'from 0.5.1 on' are signed, and its 'Verify a tag yourself' example runs verify-tag v0.5.1. There's no v0.5.1: the tags go v0.5.0 (annotated, not signed) then v0.6.0, the first tag signed under TASK-0649 (9469072d8). Anyone following the example gets 'error: tag v0.5.1 not found'. Found while preparing the v0.6.0 tag on 2026-12-15. Fix it once v0.6.0 is tagged, so the example can be run against the real tag.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The section says release tags from v0.6.0 on are signed, and tags up to v0.5.0 are annotated but not signed
- [ ] #2 The verify example uses v0.6.0, and its expected output line is the one git prints for the published v0.6.0 tag (checked by running it)
- [ ] #3 No other doc claims a 0.5.1 release or a signed tag before v0.6.0 (searched with rg)
<!-- AC:END -->
