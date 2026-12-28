---
id: TASK-1323
title: Copilot's code sandbox can't start after an update until OST restarts
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T16:50:00Z'
updated_date: '2026-12-28T08:18:00Z'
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
- [x] #1 The sandbox starts from the running file itself, also after it was replaced on disk (test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A program that belongs to the running OST starts /proc/self/exe, the file that runs, as pdf_pages.rs does since TASK-1284; ka_sandbox.rs does so now and names itself ost-ka-sandbox, since process lists would say exe. Two more places had the same path with " (deleted)" in it and take the file that is there now (installed_path): another account's window (backend.rs) and the auto-start and desktop entries (launcher_badge.rs). The other uses of current_exe() stay: the two restarts already take the new file, the rest only look at the path or are tests. Tests: desktop/src/backend_replaced_exe_tests.rs, three, each in a process of its own whose file is replaced first; each is red when its place goes back to current_exe(). Not checked with a real package update.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
After a package update and before the next start, Copilot's code sandbox, another account's window and the auto-start entry work: the sandbox starts from the running file, the other two name the new one.
<!-- SECTION:FINAL_SUMMARY:END -->
