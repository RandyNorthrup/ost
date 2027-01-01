---
id: TASK-1453
title: zbus 6.12.0 (RUSTSEC-2026-0752)
status: Done
assignee:
  - '@ci-agent'
created_date: '2027-01-01T01:02:00Z'
updated_date: '2027-01-01T02:20:00Z'
labels:
  - security
  - dependencies
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
RUSTSEC-2026-0752 (GHSA-jpqc-cvpm-8cx4, published 2026-12-31) names every zbus before 5.19.3 and 6.0 to 6.11; 6.12.0 has the fix. The dependency audit fails until the lock files hold it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cargo.lock and fuzz/Cargo.lock hold zbus 6.12.0 and nothing but what it needs changes with it; the desktop's manifest doesn't allow an older one; the third-party notices follow
- [x] #2 Dependency audit (cargo deny and cargo audit) passes
- [x] #3 What zbus 6.11 and 6.12 change is read against OST's uses of it, and all tests pass, those that talk to a D-Bus included
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. zbus and zbus_macros 6.12.0, zbus_utils 6.3.0, zruntime 0.3.1, zocket 0.3.0 and zoter 0.3.1 in the lock files, no other crate moved; the desktop's manifest asks for zbus 6.12 or later. 2. The third-party notices. 3. Read the release notes of 6.11.0, 6.11.1 and 6.12.0. 4. The dependency audit, clippy and all tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The lock files: zbus 6.12.0 needs zruntime 0.3.1, zocket 0.3.0 and (the desktop's lock only) zoter 0.3.1. Cargo also moved errno, rustix, tempfile, winapi-util, dirs-sys, termina and walkdir to other windows-sys and getrandom versions already in the lock; all put back.

Built so far (#1709): the lock files, the desktop's manifest (zbus and zbus_macros 6.12 or later) and both third-party notices.
Read against OST's uses of zbus: the release notes of 6.11.0, 6.11.1 and 6.12.0. Nothing in OST's own code had to change.
Full cloud run on the pull request's head 00e6bed1a1 (4 cores): cargo check, clippy for the workspace and for the harness, all tests (7760 passed, 0 failed, 66 ignored; 118 of them in the modules that use D-Bus), the fuzz crates' check, and the 46 tests with a message bus of their own.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
zbus 6.12.0 in both lock files with only the crates it needs (zbus_macros 6.12.0, zbus_utils 6.3.0, zruntime 0.3.1, zocket 0.3.0, zoter 0.3.1); the desktop asks for 6.12 or later. The dependency audit passes again (RUSTSEC-2026-0752). Pull request #1709.
<!-- SECTION:FINAL_SUMMARY:END -->
