---
id: TASK-0840
title: >-
  release-signing.md: v0.6.0 is the first signed release tag (there is no
  v0.5.1)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-15T18:00:00Z'
updated_date: '2026-12-17T00:33:00Z'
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
- [x] #1 The section says release tags from v0.6.0 on are signed, and tags up to v0.5.0 are annotated but not signed
- [x] #2 The verify example uses v0.6.0, and its expected output line is the one git prints for the published v0.6.0 tag (checked by running it)
- [x] #3 No other doc claims a 0.5.1 release or a signed tag before v0.6.0 (searched with rg)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Change the Signed tags section: from v0.6.0 on, tags up to v0.5.0 annotated but not signed.
2. Use v0.6.0 in the verify example; run it on a fresh clone and copy the line git prints.
3. rg the docs for other 0.5.1 or signed-tag claims and fix any.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Signed tags: "from v0.6.0 on"; tags up to v0.5.0 annotated but not signed, and `verify-tag` says `error: no signature found` for them (checked on v0.5.0).
- The verify example uses v0.6.0. On a fresh clone of RandyNorthrup/ost (2026-12-17), the documented command printed `Good "git" signature for randy.northrup@gmail.com with ED25519 key SHA256:OLTGrX/p0vds944AUztHhIEPOM80JwLsPaE+rgib6U8`, now quoted in full.
- rg over the docs (backlog, vendor, notices and lock files left out) for 0.5.1 and for signed tags: only release-signing.md made the claim. SECURITY.md names no version, and CHANGELOG.md lists signed tags (#326) under 0.6.0, which is right.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
docs/security/release-signing.md now says release tags are signed from v0.6.0 on, the first signed tag; there was no v0.5.1. Its "Verify a tag yourself" example runs verify-tag on v0.6.0 and quotes the full line git prints.

Changes:
- Signed tags: "from 0.5.1 on" is now "from v0.6.0 on". Tags up to v0.5.0 stay unsigned, and the section notes that `verify-tag` says `error: no signature found` for them.
- The example verifies v0.6.0 instead of the nonexistent v0.5.1. Its expected output now has the key's full fingerprint.

Checks:
- Ran the documented commands on a fresh clone: v0.6.0 gives the Good signature line for randy.northrup@gmail.com with SHA256:OLTGrX/p0vds944AUztHhIEPOM80JwLsPaE+rgib6U8. v0.5.0 gives "error: no signature found".
- rg over the docs: no other 0.5.1 or earlier signed-tag claim.
<!-- SECTION:FINAL_SUMMARY:END -->
