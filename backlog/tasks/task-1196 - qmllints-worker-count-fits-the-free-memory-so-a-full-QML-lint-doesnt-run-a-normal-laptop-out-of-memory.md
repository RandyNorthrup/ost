---
id: TASK-1196
title: >-
  qmllint's worker count fits the free memory, so a full QML lint doesn't run a
  normal laptop out of memory
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-26T06:43:00Z'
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
- [ ] #1 lint.sh qml and qmllint.py's --jobs default use min(CPUs, MemAvailable / 2.5 GB), at least 1; an explicit --jobs and CI stay as they are; one output line says how many workers and why
- [ ] #2 A test reads a made-up /proc/meminfo and checks the count; a red drill without the memory term fails it
- [ ] #3 CONTRIBUTING.md says it where the lint is described
<!-- AC:END -->
