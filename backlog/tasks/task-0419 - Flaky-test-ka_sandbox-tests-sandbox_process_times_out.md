---
id: TASK-0419
title: Flaky test ka_sandbox::tests::sandbox_process_times_out
status: Done
assignee:
  - '@t419'
created_date: '2026-12-01T12:21:00Z'
updated_date: '2026-12-01T20:45:00Z'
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
- [x] #1 The cause of the sandboxExecution result is identified from CI logs and a reproduction under load, with before failure counts
- [x] #2 The cause is fixed (product code or test hosting, whichever is at fault), not hidden by a wider timeout
- [x] #3 Several hundred runs under load (CPU stress, one CPU) show no failure after the fix, with after counts recorded
- [x] #4 An unexpected sandbox exit reports how the process ended (signal or exit code) so a crash is distinguishable from a timeout
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read run(), child startup, harden()/filter() and failure_reason assignment; pull the failing CI log.
2. Reproduce on GitHub runners (same container as CI) with a diagnostic build that traps SIGSYS and prints the syscall, under stress-ng and taskset -c 0, counting failures over 300 runs per scenario.
3. Fix the cause; report the child exit status on an unexpected stop.
4. Rerun the same loops on the fix; record after counts.
5. PR, CI, Codex, threads, Done.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- CI run 46630909646 (the only failing run left; prune-runs deleted the others): failed 0.3 s in, before the 500 ms deadline, with sandboxExecution, so the child died (EOF) rather than timing out late.
- Cause: the test child ran child_main()/harden() on a libtest worker thread. TSYNC also filtered libtest's main thread, which could still be finishing pthread_create (glibc restores the signal mask with rt_sigprocmask after clone, and rt_sigprocmask is not allowed), so a loaded machine got the whole child killed with SIGSYS. Production calls child_main() first thing in main(), on the only thread, so it is not affected.
- Fix: the test child takes over in an .init_array constructor before libtest's main, on its only thread like production. The wait probe parks a helper thread before hardening, so TSYNC still has a thread to cover. Unexpected exits now name the signal or exit code in the message (new test a_sandbox_that_dies_says_how).
- PR #141.

- Reproduction (hosted runners, 4 vCPU, CI container; runs 46732786551 before, 46732796068 after). sandbox_process_times_out under stress-ng --cpu 4: 19/300 failed before (main code) and 3/300 (diagnostic build), 0/300 after. With stress plus taskset to CPU 0: 48/300 and 57/300 before, 0/300 after. All six process tests in parallel under stress: 7/100 before, 0/100 after. Idle: 0/300 in each build.
- Diagnostic build (seccomp trap plus a SIGSYS handler): the handler never ran, and every failed child died with wait status 159 (SIGSYS). The kernel only does that when the trapping thread has SIGSYS blocked, which points to pthread_create's all-signals-blocked window on libtest's main thread.
- Repeated runs stopped at 1,000 after-fix iterations, 700 of them under load, with 0 failures.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed the flaky ka_sandbox process tests (sandbox_process_times_out, and the same flake in oversized_answers_become_errors and plan_runs_in_the_sandbox_process).

Cause: the test child ran the sandbox (child_main/harden) on a libtest worker thread. The seccomp filter goes on with TSYNC, so it also covered libtest's main thread, which could still be finishing pthread_create. glibc restores the signal mask there with rt_sigprocmask, which the filter forbids. On a loaded runner, the main thread was held back long enough that the whole child got killed with SIGSYS. The parent then read EOF and reported sandboxExecution 0.2-0.3 s in, before the 500 ms deadline. Production (ost-desktop --ka-sandbox) calls child_main() first thing in main(), on the only thread, so it is not affected. Timeout handling and classification were correct, and the test timing is unchanged.

Changes (desktop/src/ka_sandbox.rs):
- The test child takes over in an .init_array constructor before libtest's main, so it hardens on its only thread like production. The wait probe parks a helper thread before hardening, so the TSYNC check still covers a second thread.
- When the sandbox process goes away by itself, the failure message names how it ended: "(killed by SIGSYS: a system call the sandbox forbids)", "(exit code 3)" and so on. The failure reason stays sandboxExecution.
- New test a_sandbox_that_dies_says_how.

Evidence (hosted runners, CI container, 4 vCPU): under stress-ng, and under stress-ng with taskset to CPU 0, the test failed 127 times in 1,200 runs before and 0 times in 600 runs after. The parallel process-test sweep under stress went from 7/100 failing to 0/100. Idle: 0/300 both before and after. PR #141: CI green.
<!-- SECTION:FINAL_SUMMARY:END -->
