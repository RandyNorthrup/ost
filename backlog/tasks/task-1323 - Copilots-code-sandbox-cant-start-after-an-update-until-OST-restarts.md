---
id: TASK-1323
title: Copilot's code sandbox can't start after an update until OST restarts
status: To Do
assignee: []
created_date: '2026-12-27T16:50:00Z'
labels:
  - desktop
  - copilot
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code. ka_sandbox.rs starts its process through std::env::current_exe(). Once a package update has put another file in the running program's place, that path ends in " (deleted)" and starting it fails, so a Copilot answer that runs code fails until OST is restarted. pdf_pages.rs had the same and starts /proc/self/exe, which stays the running file (TASK-1284).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sandbox starts from the running file itself, also after it was replaced on disk (test)
<!-- AC:END -->
