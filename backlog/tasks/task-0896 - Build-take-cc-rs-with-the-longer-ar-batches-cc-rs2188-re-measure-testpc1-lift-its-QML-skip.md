---
id: TASK-0896
title: >-
  Build: take cc-rs with the longer ar batches (cc-rs#2188), re-measure testpc1,
  lift its QML skip
status: To Do
assignee: []
created_date: '2026-12-19T04:26:00Z'
updated_date: '2026-12-26T05:35:00Z'
labels:
  - build
  - ci
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0891 found the build script archive of ost-desktop (~1,000 objects, 1-2.5 GB) written once per 4,000-byte batch of object paths: cc-rs runs one ar cq per batch and GNU ar rewrites the whole archive each time, which took 1,204 s on testpc1 (109 s on testpc2) for one archive. The fix upstream, rust-lang/cc-rs#2188 (64 KiB batches outside Windows), was merged on 2026-12-19 (commit 191911a74), after cc 1.15.0, so it ships in cc's next release; OST locks cc 1.13.0. Meanwhile the merge loop's Rust check leaves testpc1 out for PRs that change desktop/qml/ or desktop/build.rs (~/.local/share/ost-remaining/rustcheck_pr_check.sh, test_rustcheck_pr_check.sh). Built so far: nothing; waits for the cc release.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Once a cc release contains rust-lang/cc-rs#2188: Cargo.lock takes it (cargo update -p cc), box-tested (build, tests and clippy on a build box, as the BOX-TEST RULE asks), CI green
- [ ] #2 The archive step re-measured on testpc1 with that cc, as in TASK-0891 (the last build's objects archived the way cc now does): its time against the 1,204 s
- [ ] #3 If testpc1's archive step is then a few minutes at most, rustcheck_pr_check.sh no longer leaves testpc1 out for QML or desktop/build.rs PRs (shared-script rule; its test updated); otherwise the skip stays and the numbers are noted
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- State check 2026-12-26 (main babc5d5f7): nothing built, so To Do is right. cc 1.16.0 (crates.io, 2026-12-25) contains cc-rs#2188 (GitHub compare 191911a74...cc-v1.16.0: 13 ahead, 0 behind); main locks cc 1.14.0. Missing: all three criteria, starting with #1 (cargo update -p cc to 1.16.0, box-tested). Owner: ci.
<!-- SECTION:NOTES:END -->
