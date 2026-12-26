---
id: TASK-0926
title: Run the harness flows on pull requests, not only on main
status: Done
assignee:
  - '@claude'
created_date: '2026-12-20T19:03:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - ci
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The harness flows (tools/coverage/flows: settings, calendar, files, chat, chat_load, chat-cold, chat_push_apply, chat-empty) run only in the Coverage workflow. That runs on pushes to main, on schedules, by hand, and on a pull request only when it changes coverage.yml. So a pull request that breaks a flow is found after it merges. #804 showed this: its own flow changes never ran on the PR, and a drill run had to stand in.

Numbers (Coverage run 50662878667, 2026-12-20):
- The Statement coverage job took 27 min: 16 min of instrumented unit tests, then the Integration flows step at 7 min 46 s. That step is about 3.5 min building the instrumented app and mock services, then 257 s running the 8 flows.
- ci.yml's Build and test job already builds ost-desktop with the test-harness features (debug, not instrumented).

Options:
- (a) Coverage on pull_request with a paths filter (desktop/**, src/**, tools/coverage/flows/**, tools/mock-services/**): about 27 min of instrumented build and tests per PR, and the nightly branch job unless it's kept to its schedule.
- (b) A flows step in ci.yml's Build and test, after its build: build ost-mock-services and run tools/coverage/flows/run.py against target/debug/ost-desktop, with the device fixtures the flows need. About 5–6 min more, no instrumentation.

Recommended: (b). Coverage keeps its instrumented flows for the coverage figures on main. ci.yml is the CI agent's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The harness flows run on every pull request that changes desktop/**, src/**, tools/coverage/flows/** or tools/mock-services/**, and a failing flow fails the pull request's checks
- [x] #2 They run against a build the pull request's CI already makes, without coverage instrumentation, and the time they add is measured and recorded here
- [x] #3 A red drill: a pull request that breaks a flow fails the new check
- [x] #4 The CI agent, who owns ci.yml, has agreed the change
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built (#815, 2026-12-21): a step of Build and test (no new job, so the required checks stay), the CI agent's review points in: timeout 15 minutes, mock services only (no account, token or secret: a fork's pull request runs it), no re-run, the flows' logs uploaded on a failure, the last line and an error annotation naming the flow and its first failed check; run.py fails every flow on 'Binding loop detected' itself; teams-cli's test-support joins TEST_FEATURES, so the build makes ost-mock-services (its own build in the step rebuilt the dependencies with other features: 4 min 54 s).
- Time it adds: the step, 291 s, 290 s and 254 s in three green runs (8 of 8 flows each; run 50690052919, attempts 1 to 3).
- Red drill (#816, closed): the settings flow's check broken on purpose; the step failed with 'Harness flows: first failure: settings: steps.txt:8: expect 30 settingsBackend.readReceipts == "red drill": settingsBackend.readReceipts was true, not "red drill", after 30.0s' (run 50704229502).
- Found on the way: the job's shell is dash (no PIPESTATUS, and -e kept inside a pipeline's group); the step is POSIX sh.
- Open: AC #4, the CI agent's agreement (its review of #815).

- AC #4: the CI agent reviewed #815 and approved it at 622efc3d8 (2026-12-21), after its one required change (agent-build.yml's TEST_FEATURES as CI's, so ghbuild's harness-tests builds make ost-mock-services too) and its optional one (no python3 fallback).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. The harness flows run in CI's Build and test on every pull request that changes desktop/, src/, the flows or the mock services, on the PR's own non-coverage build and its mock services, in POSIX sh (992e0a5ad, f06a46e12, 4ddfabdb7, 583c4cfa5). The step adds 254-291 s (run 50690052919). The red drill #816 failed the new check (run 50704229502). The CI agent approved #815 at 622efc3d8 after its change to agent-build.yml's test features (3e01c7e15).
<!-- SECTION:FINAL_SUMMARY:END -->
