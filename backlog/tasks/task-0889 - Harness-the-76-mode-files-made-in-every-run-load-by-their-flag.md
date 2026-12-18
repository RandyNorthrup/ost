---
id: TASK-0889
title: 'Harness: the 76 mode files made in every run load by their flag'
status: To Do
assignee: []
created_date: '2026-12-18T22:07:00Z'
labels:
  - harness
  - test
  - ci
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0866 split HarnessTimers.qml into one HarnessMode_<flag>.qml per mode; HarnessTimers.qml makes a mode file only when the run has one of the flags on its third line. 76 of the 430 files say `// harness-flags: always` instead, so every harness run creates them: tools/harness/harness_modes.py (Block.gating) only counts a timer as gated when its running: starts with a plain test of its flag (indexOf("--x") >= 0, some(a => a.startsWith("--x")), or a property read from find(a => a.startsWith("--x="))), and a block with a handler that runs on its own (Component.onCompleted, on...Changed) or that is not a Timer counts as always. Examples: --call-toast-test reads its flag with find(a => a.indexOf("--call-toast-test=") === 0); before the split --embedded-apps-test's chatId binding ran in every run and logged a harness refusal (fixed by the split, since that file is gated). Built so far: nothing; the list is `grep -l "^// harness-flags: always$" desktop/qml/HarnessMode_*.qml`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of the 76 files either names its flags (the blocks' running: start with a plain test of the flag, handlers gated the same way, or harness_modes.py taught the forms they use) or keeps always with a comment saying why it must run in every harness run
- [ ] #2 harness_modes.py check passes, CI's --harness-modes-check loads every file, and a run with one flag creates only that mode's files plus the always ones that remain
- [ ] #3 A before/after sample of the changed modes (offscreen where they run without an account) logs the same
<!-- AC:END -->
