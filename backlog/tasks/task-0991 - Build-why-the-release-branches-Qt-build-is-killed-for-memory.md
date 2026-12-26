---
id: TASK-0991
title: 'Build: why the release branches'' Qt build is killed for memory'
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-22T00:00:00Z'
updated_date: '2026-12-25T22:30:00Z'
labels:
  - build
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The release/0.6.x desktop builds were OOM-killed on a 10 GB build box. This file was never written when the number was given out; it is filled in at the 2026-12-25 backlog collection from the commits that name the task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cause is found and recorded, and main is guarded against it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the commits: Qt 6.10.2's ahead-of-time QML compiler took 8.9 GB, every time, for the release branches' single unsplit 1.7 MB HarnessTimers.qml (--only-bytecode 0.09 GB), and a 10 GB build box OOM-killed it. Main has been fine since TASK-0866 split that file (its largest now about 0.7 GB). The guard that keeps it so is 1ba4fe9c6: every QML file over 2 GB is named, and CI fails on it. Recorded in docs/desktop-backend.md. On main; not yet in a release tag.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Found: the release branches' unsplit HarnessTimers.qml needs 8.9 GB in Qt 6.10.2's qmlcachegen, which a 10 GB box can't give; main avoids it since its split. Guarded on main by 1ba4fe9c6 (a cargo warning naming any QML file over 2 GB, a failure in CI); recorded in docs/desktop-backend.md.
<!-- SECTION:FINAL_SUMMARY:END -->
