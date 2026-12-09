---
id: TASK-0649
title: >-
  Release gates: signed release tags verified by the release workflow, fuzzing
  on the release commit before publishing
status: Done
assignee:
  - '@openssf-badge'
created_date: '2026-12-09T03:10:00Z'
updated_date: '2026-12-09T14:28:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OpenSSF silver version_tags_signed (tags were annotated, not signed) and gold dynamic_analysis (fuzzing and sanitizers ran weekly, not on the release's own commit). Built so far: Sigstore attestations and an ML-DSA-87 signature on every release file; weekly fuzz.yml (18 libFuzzer targets) and sanitizers.yml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Release tags are made signed: the repository's git config signs annotated tags with a dedicated SSH key whose public half is in .github/release-tag-signers
- [x] #2 release.yml refuses a tag that is lightweight, unsigned, or signed by a key not in .github/release-tag-signers as it is on main
- [x] #3 release.yml runs every fuzz target on the tagged commit without the build cache, and publishes nothing unless that run passes
- [x] #4 release-signing.md, fuzzing.md and SECURITY.md describe both, including how anyone verifies a tag
- [x] #5 Every build and package keeps debugging information when asked with its usual switch (cargo profile variables, DEB_BUILD_OPTIONS=nostrip, rpmbuild --with debuginfo, NO_STRIP, makepkg debug, flatpak-builder), documented in docs/desktop.md
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Generated ~/.ssh/ost_release_tag_signing (Ed25519, SHA256:OLTGrX/p0vds944AUztHhIEPOM80JwLsPaE+rgib6U8) on the release laptop; /home/randy/coding/ost/.git/config: gpg.format=ssh, user.signingKey, tag.gpgSign=true.
- Checked locally: a tag signed with the key passes `git verify-tag` against .github/release-tag-signers; an annotated unsigned tag fails ("no signature found").
- v0.5.0 and older stay unsigned (the tag ruleset forbids moving tags).

- build_preserve_debug: the RPM spec stripped debug info always (debug_package nil + brp-strip); now `rpmbuild --with debuginfo` builds with it and makes -debuginfo/-debugsource. Checked with rpmspec -P in fedora:45 (linuxlt docker): the cargo variables appear only with --with debuginfo. A full rpmbuild --with debuginfo was not run.

- Dry run 48218857692: the four fuzz shards ran through workflow_call and passed with the rest of CI; its ubuntu job failed on main's packed-relocation AppImage bug, fixed separately in #329 (TASK-0650). Rebased on 65cd09f5 for a clean dry run.
- Added the tag key to docs/security/secrets.md, the badge map rows and CONTRIBUTING's test table.

- agy review 1 (dc357bf3), all four fixed: fuzz findings upload only on failure when the release calls the Fuzz workflow (a passing run's logs landed in the release job's merged artifact download, among the published files); the tag check also requires the signed tag object's own name and commit to match the pushed tag (tested: an rc tag re-pushed as the final name is refused); build-appimage.sh honours a caller's NO_STRIP=1 (skips its strip and the check); the RPM debuginfo build skips the path remapping so find-debuginfo sees real paths. A full rpmbuild --with debuginfo is not test-built (no container runtime on the free build boxes).

- rpmbuild --with debuginfo test-built on a GitHub runner (run 48280174774, Fedora 45): -debuginfo and -debugsource packages written, with the .debug file and the .rs sources.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Release gates for the OpenSSF badge, plus debugging information on request.

- Signed tags: .github/release-tag-signers lists the release tag key (Ed25519, on the release laptop; the repository signs annotated tags with it). release.yml refuses a v* tag that is lightweight, unsigned, signed by a key not in the file on main, or whose signed tag object names another tag or commit.
- Fuzzing gate: release.yml calls fuzz.yml on the tagged commit (every target 2 minutes, no cache); the release job needs it. Called from the release, findings go to the log instead of artifacts.
- Debugging information: rpmbuild --with debuginfo (RPM_WITH=debuginfo for build-rpm.sh) and NO_STRIP=1 for build-appimage.sh; docs/desktop.md lists every format.
- Docs: release-signing.md (Signed tags), fuzzing.md, SECURITY.md, secrets.md, CONTRIBUTING.md, the badge map.

Checks: release dry run 48275911358 green (every package, all fuzz shards, CI, release job); rpmbuild --with debuginfo test build 48280174774 green (-debuginfo/-debugsource with .debug and sources); tag signature and tag-name checks tested locally; agy clean after two rounds of fixes.
<!-- SECTION:FINAL_SUMMARY:END -->
