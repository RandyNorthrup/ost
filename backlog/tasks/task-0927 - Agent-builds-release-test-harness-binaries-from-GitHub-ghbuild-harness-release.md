---
id: TASK-0927
title: >-
  Agent builds: release test-harness binaries from GitHub (ghbuild harness
  --release)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-20T19:17:00Z'
updated_date: '2026-12-20T19:56:00Z'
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
- [x] #1 agent-build.yml builds cargo build --release -p ost-desktop --features test-harness for kind harness with release=true, and records which profile it built
- [x] #2 ghbuild.sh harness --release dispatches it, refuses an artifact that is not a release build, and says so when main's workflow cannot yet
- [x] #3 test_ghbuild.sh covers harness --release, a debug artifact for it, and --release for a kind without one
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-20, CI agent:
  - agent-build.yml: kind harness with release=true runs `cargo build --release -p ost-desktop --features test-harness`, and writes out/profile.txt (release or debug).
  - ghbuild.sh (shared, ~/.local/share/ost-remaining) takes --release for harness. It refuses an artifact whose profile.txt isn't release, and refuses with a reason while main's agent-build.yml doesn't name "harness --release".
  - test_ghbuild.sh has 5 new cases: harness --release accepted; an artifact with no profile refused; a debug artifact refused; clippy --release refused; an older main workflow refused. All pass, and against the old ghbuild.sh all 5 fail.
- Live test: this branch's workflow, dispatched with kind=harness release=true (run 50668720599). Build step 32 min, success. The artifact's profile.txt says release; ost-desktop is 355 MB, no debug_info, the test harness included, the same size as the release builds made on the test PCs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
ghbuild can now make the release test-harness builds that start-up and memory measurements use, on GitHub, instead of taking a booked test PC or the MacBook for about 45 minutes per pair.

Changes:
- .github/workflows/agent-build.yml: kind harness with release=true builds `cargo build --release -p ost-desktop --features test-harness`, and writes out/profile.txt, release or debug.
- ghbuild.sh (the agents' script, outside the repository; already installed): `ghbuild.sh <worktree> harness --release` dispatches it, takes only an artifact whose profile.txt says release, and refuses with a reason until main's workflow has it.

Tests:
- test_ghbuild.sh: 5 new cases, all failing against the old script (red drill).
- A live run of this branch's workflow (50668720599): a 355 MB release ost-desktop with the harness and profile.txt release, built in 32 min.
<!-- SECTION:FINAL_SUMMARY:END -->
