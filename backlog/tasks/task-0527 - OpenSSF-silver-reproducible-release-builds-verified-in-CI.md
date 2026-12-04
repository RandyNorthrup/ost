---
id: TASK-0527
title: 'OpenSSF silver: reproducible release builds, verified in CI'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:45:00Z'
updated_date: '2026-12-04T05:46:00Z'
labels:
  - security
  - ci
  - packaging
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OpenSSF Best Practices silver `build_repeatable` (MUST; gold `build_reproducible`) is unmet: packages set SOURCE_DATE_EPOCH and build --locked, but nobody has rebuilt a release and compared it bit for bit, and Rust/Qt/packaging may embed build paths and timestamps.

Built so far: SOURCE_DATE_EPOCH from the commit time in release.yml for the .deb/.rpm and the SBOM; fetch-bundled-sources.sh uses tar --sort=name --mtime.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Release builds set SOURCE_DATE_EPOCH from the tagged commit and pass --remap-path-prefix so no build path is embedded in Rust output
- [ ] #2 Qt rcc/qmlcachegen output and packaging archives (tar, zip, .deb, .rpm, AppImage) have deterministic ordering, owners and mtimes
- [ ] #3 A CI workflow (weekly and on release-workflow changes) builds the Linux release twice in different paths and compares the hashes, running diffoscope on a mismatch
- [ ] #4 docs/security/reproducible-builds.md says how to verify a release and documents any format that can't be made reproducible and how far it gets
- [ ] #5 docs/security/openssf-best-practices.md build_repeatable and build_reproducible rows updated with the evidence
<!-- AC:END -->
