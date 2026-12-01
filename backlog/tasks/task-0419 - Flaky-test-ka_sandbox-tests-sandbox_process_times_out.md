---
id: TASK-0419
title: Flaky test ka_sandbox::tests::sandbox_process_times_out
status: In Progress
assignee:
  - '@t419'
created_date: '2026-12-01T12:21:00Z'
updated_date: '2026-12-01T12:22:00Z'
labels:
  - desktop
  - tests
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/src/ka_sandbox.rs: sandbox_process_times_out runs `while (true) {}` with timeout_ms = 500 and expects failure_reason "runTimeout". It failed about three times in two days in CI's "Build and test" job (e.g. run 46630909646: left "sandboxExecution", right "runTimeout", 0.3 s into the test) on PRs that don't touch the sandbox, and passed on rerun. Find the real cause under load, fix the cause (product code if a real timeout is misreported, the test only if its timing is genuinely the issue) and prove it with repeated runs under load.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause of the sandboxExecution result is identified from CI logs and a reproduction under load, with before failure counts
- [ ] #2 The cause is fixed (product code or test hosting, whichever is at fault), not hidden by a wider timeout
- [ ] #3 Several hundred runs under load (CPU stress, one CPU) show no failure after the fix, with after counts recorded
- [ ] #4 An unexpected sandbox exit reports how the process ended (signal or exit code) so a crash is distinguishable from a timeout
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read run(), child startup, harden()/filter() and failure_reason assignment; pull the failing CI log.
2. Reproduce on GitHub runners (same container as CI) with a diagnostic build that traps SIGSYS and prints the syscall, under stress-ng and taskset -c 0, counting failures over 300 runs per scenario.
3. Fix the cause; report the child exit status on an unexpected stop.
4. Rerun the same loops on the fix; record after counts.
5. PR, CI, Codex, threads, Done.
<!-- SECTION:PLAN:END -->
