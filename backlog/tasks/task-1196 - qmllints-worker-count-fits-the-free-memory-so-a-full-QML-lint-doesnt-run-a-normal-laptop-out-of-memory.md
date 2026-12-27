---
id: TASK-1196
title: >-
  qmllint's worker count fits the free memory, so a full QML lint doesn't run a
  normal laptop out of memory
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-26T06:43:00Z'
updated_date: '2026-12-27T14:44:00Z'
labels:
  - ci
  - tooling
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A full tools/lint/lint.sh qml starts one qmllint per CPU (tools/lint/qmllint.py's --jobs default is os.cpu_count()). qmllint takes 1.8 GB and more for the largest QML files, so on a laptop with 7.7 GB several workers ran it out of memory (2026-12-26 06:35 UTC). Any contributor with a normal laptop can hit the same. The default becomes min(CPUs, MemAvailable / 2.5 GB), at least 1; an explicit --jobs and CI keep what they have.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 lint.sh qml and qmllint.py's --jobs default use min(CPUs, MemAvailable / 2.5 GB), at least 1; an explicit --jobs and CI stay as they are; one output line says how many workers and why
- [x] #2 A test reads a made-up /proc/meminfo and checks the count; a red drill without the memory term fails it
- [x] #3 CONTRIBUTING.md says it where the lint is described
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. qmllint.py: default_jobs(cpus, MemAvailable, ci) and mem_available(meminfo); --jobs default from it outside CI; one line with the number and why.
2. lint.sh qml: no --jobs of its own (QMLLINT_JOBS to set one).
3. test_qmllint.py DefaultJobs with a made-up meminfo; red drill without the memory term.
4. CONTRIBUTING.md line.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far on task-1196-qmllint-jobs-mem: qmllint.py's cpu_count(), mem_available() and default_jobs(); the --jobs default and its output line; lint.sh qml without a --jobs of its own (QMLLINT_JOBS); DefaultJobs tests; CONTRIBUTING.md. Owner: ci.

- Without --jobs: CI (CI=true) keeps one per CPU (sched_getaffinity, as nproc counted it for lint.sh's --jobs before); elsewhere min(CPUs, MemAvailable / 2.5 GB), at least one; without a MemAvailable line (macOS) one per CPU. Output: "qmllint: <n> at once (<why>)", e.g. on the laptop (8 CPUs, 4.9 GB available): 1, "8 CPUs, but 4.9 GB available, 2.5 GB each". An explicit --jobs is used as given ("--jobs").
- #2: test_qmllint.DefaultJobs, 4 tests (a made-up /proc/meminfo with MemAvailable 5600000 kB gives 2 of 8; at least one; no more than the CPUs; CI and unknown memory one per CPU): pass. Red drill with `jobs = cpus` in place of the memory term: 2 of 4 fail (test_free_memory_holds_the_workers_down, test_at_least_one_and_no_more_than_the_cpus). Only this class was run on the laptop: the rest of test_qmllint.py runs qmllint.
- #3: CONTRIBUTING.md, Code style, after the cut-short paragraph: the 1.8 GB, the 2.5 GB per qmllint, QMLLINT_JOBS and --jobs.

- #1: the worker line read on a laptop (8 CPUs, 4.0 GB available), one small file each: without --jobs "qmllint: 1 at once (8 CPUs, but 4.0 GB available, 2.5 GB each)"; --jobs 3 "qmllint: 3 at once (--jobs)"; CI=true "qmllint: 8 at once (8 CPUs, CI)". lint.sh qml passes --jobs only from QMLLINT_JOBS.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A full QML lint starts no more qmllints at once than free memory has room for: min(CPUs, MemAvailable / 2.5 GB), at least one. CI keeps one per CPU; an explicit --jobs, or QMLLINT_JOBS through lint.sh, is used as given; without a MemAvailable line it is one per CPU. The first output line says how many and why. Tests with a made-up /proc/meminfo; CONTRIBUTING.md says it.
<!-- SECTION:FINAL_SUMMARY:END -->
