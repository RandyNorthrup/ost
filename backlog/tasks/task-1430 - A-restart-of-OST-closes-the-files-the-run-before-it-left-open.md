---
id: TASK-1430
title: A restart of OST closes the files the run before it left open
status: Done
assignee:
  - '@compose'
created_date: '2026-12-31T11:29:00Z'
updated_date: '2026-12-31T11:29:00Z'
labels:
  - desktop
  - bug
  - rust
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST restarts itself by exec: Save and restart, Sign out, a sign-in that needs a new start, a start stuck in the audio device list. exec keeps every descriptor that is not marked close-on-exec. Rust marks its own; Qt, Chromium and the graphics drivers leave many unmarked, more than 70 with a web page open.

So each restart passed on the sockets, pipes and shared memory of the run before it. The process behind an open web page kept its connection that way, never noticed that its OST was gone and went on running, and a second restart left another one.

What OST itself was started with has to stay open: the AppImage's runtime leaves the read end of a pipe in the program it starts and unmounts the image, OST's own files, once nobody holds it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a restart OST has the descriptors it was started with, and none that the run before it opened
- [x] #2 What OST was started with stays open over every kind of restart, as the AppImage's runtime needs it
- [x] #3 The earlier run's child processes are collected when they end; one that runs on isn't waited for, and one the new run started is left alone
- [x] #4 CI restarts OST from a run with a web page open and compares the descriptors
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. main notes first thing which descriptors and which child processes OST begins with (desktop/src/restart_fds.rs).
2. Both places where OST restarts itself go through restart_fds::exec, which marks every other descriptor from 3 up close-on-exec.
3. The child processes noted at the start are waited for, each in a small thread of its own: Chromium's end once their connections close, one of the others may run on for hours.
4. tools/ci/audio-start-test.sh starts every OST with one more descriptor open, which must stay, and has a case that restarts from a run with a web page open (--restart-test).
5. docs/security/unsafe-audit.md: the three system calls.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence, 2026-12-31, in the container CI uses, both clippys clean, 1930 desktop tests passed and none failed:
- #1: audio-start-test.sh, twice. Case 1 (the start stuck in the audio device list) and case 5 (Save and restart, from a run with a web page open): the new run begins with 0 1 2 3 9, as the first one did. With nothing marked, case 5 fails: the new run begins with 31 more. The unit test a_restart_keeps_what_ost_was_started_with_and_no_more turns red too.
- #2: descriptor 9 is open when the test starts OST and is there after both kinds of restart. With it marked too, case 1 and the same unit test fail.
- #3: a_restart_collects_the_first_runs_ended_processes: two that ended are collected, one that runs on is not waited for, and one the new run started is left to it. Red when nobody waits, and red when any child process is taken.
- #4: case 5 of audio-start-test.sh, a step of CI's desktop job.

Seen in a real session, with an earlier form of this change that did not collect the ended processes yet (Ubuntu under WSL, a web page open): two restarts of an installed build and one of an AppImage. 72 or 73 files closed each time, the four web processes of the run before had ended within 5 s, the port was free, the page opened again, and the AppImage's files were still mounted. Two of the four stayed listed as ended, with 0 MB: what #3 is for.

When the list of open files cannot be read, the restart goes ahead as before and the log says so.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A restart of OST begins with the files OST was started with and closes everything the run before it opened, so the process behind an open web page ends instead of staying in memory. The run before's ended child processes are collected. desktop/src/restart_fds.rs; CI restarts OST from a run with a web page open and compares the descriptors.
<!-- SECTION:FINAL_SUMMARY:END -->
