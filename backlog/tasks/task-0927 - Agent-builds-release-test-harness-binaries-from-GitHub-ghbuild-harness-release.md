---
id: TASK-0927
title: >-
  Agent builds: release test-harness binaries from GitHub (ghbuild harness
  --release)
status: To Do
assignee: []
created_date: '2026-12-20T19:17:00Z'
labels:
  - ci
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Start-up and memory measurements (docs/perf/benchmarks.md) use release builds with the test harness, but ghbuild's harness kind builds debug only, so each measurement needs a test PC or the MacBook for two release builds (about 45 minutes of a booked box). The agent-build workflow can make them on GitHub's runners in CI's container.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 agent-build.yml builds cargo build --release -p ost-desktop --features test-harness for kind harness with release=true, and records which profile it built
- [ ] #2 ghbuild.sh harness --release dispatches it, refuses an artifact that is not a release build, and says so when main's workflow cannot yet
- [ ] #3 test_ghbuild.sh covers harness --release, a debug artifact for it, and --release for a kind without one
<!-- AC:END -->
