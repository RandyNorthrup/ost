---
id: TASK-0938
title: A QML or JS file in desktop/qml that build.rs does not list fails the build
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-21T08:10:00Z'
updated_date: '2026-12-21T08:13:00Z'
labels:
  - ci
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/build.rs builds in only the .qml and .js files its lists name. For one in desktop/qml that no list has, it printed a cargo warning and built on, so a new component (test-infra's SearchCarousel.qml, 2026-12-21) was silently left out of the binary, and a Loader that names it found nothing at run time. A warning in a long build log is easy to miss; the build should stop and say which file to add to which list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A .qml or .js file in desktop/qml that none of build.rs's lists has (the main list, the harness list, the singletons, the harness modes) stops the build with an error naming the file and the list to add it to
- [ ] #2 Unit tests cover the check (what counts as unlisted, and the message), and a red drill shows a build with an unlisted file fails
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. desktop/src/qml_list.rs, shared by build.rs and the crate's tests (as qml_cache_key.rs is): which .qml/.js files no list has, and the error naming each and its list.
2. build.rs: replace the cargo warning with that check; exit 1 with the error.
3. Unit tests in main.rs (qml_list_tests).
4. ghbuild: harness-tests filtered to qml_list (the build plus the tests), and a red drill: clippy on a snapshot with an unlisted qml/RedDrillUnlisted.qml, which must fail with the error.
<!-- SECTION:PLAN:END -->
