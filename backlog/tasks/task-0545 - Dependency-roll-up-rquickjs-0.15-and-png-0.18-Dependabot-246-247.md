---
id: TASK-0545
title: 'Dependency roll-up: rquickjs 0.15 and png 0.18 (Dependabot #246, #247)'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-05T06:11:00Z'
updated_date: '2026-12-05T06:35:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex doesn't review Dependabot's pull requests, and both fail to build: rquickjs 0.15 removed Ctx::execute_pending_job, and png 0.18's decoder needs a BufRead source and returns an Option buffer size. Redo them on our own branch with the API fixes and fresh notices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 rquickjs 0.15.0: the knowledge agent's sandbox runs queued jobs with Ctx::drain_jobs, still honours the plan time limit, and its tests pass
- [ ] #2 png 0.18.1: the tray icons and the video test's decoder build and the tray tests pass
- [ ] #3 Third-party notices and the Flatpak cargo-sources.json regenerated; CI passes
<!-- AC:END -->
