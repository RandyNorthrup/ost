---
id: TASK-1017
title: >-
  Build: name any QML file whose qmlcachegen passes 2 GB (a warning at home, a
  failure in CI)
status: To Do
assignee: []
created_date: '2026-12-23T04:08:00Z'
labels:
  - build
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From TASK-0991 (2026-12-23): Qt 6.10.2 qmlcachegen ahead-of-time compiler took 8.9 GB RSS for the release branches unsplit 1.7 MB HarnessTimers.qml (20 of 20 runs, 27-29 s; --only-bytecode 0.09 GB), and winpc 10 GB WSL OOM-killed it during a test-harness build. Main is fine since TASK-0866 split that file (biggest qmlcachegen 0.66 GB, Main.qml), but nothing stops one QML file growing back into it. The vendored qt-build-utils (vendor/qt-build-utils, already OST-patched for its qmlcachegen stage) runs NUM_JOBS qmlcachegens at once; read each one peak RSS from its own wait4 (getrusage(RUSAGE_CHILDREN) would also count the C++ compiler and cannot name the file). Above OST_QMLCACHEGEN_LIMIT_MB (default 2048): a cargo:warning naming the file and its size, never a failed build for somebody building at home with another Qt. With OST_QMLCACHEGEN_LIMIT_FAIL=1, which CI sets, the build fails naming the file.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each qmlcachegen run reads its own peak RSS (wait4, unix); a file above OST_QMLCACHEGEN_LIMIT_MB (default 2048) gets a cargo:warning with its name and size; a killed qmlcachegen (signal, OOM) says so with the file name
- [ ] #2 With OST_QMLCACHEGEN_LIMIT_FAIL=1 the build fails naming every file above the limit; without it the build never fails for memory; ci.yml sets it for the jobs that build ost-desktop
- [ ] #3 Red drill on a build box: OST_QMLCACHEGEN_LIMIT_MB=100 warns, and with the CI variable fails, naming the biggest files; the same build at the default limit is clean
- [ ] #4 docs/desktop-backend.md (the vendored qt-build-utils changes) and the vendored Cargo.toml comment describe it
<!-- AC:END -->
