---
id: TASK-0518
title: >-
  Crash after the idle preload of Calendar and the call window ("Model size of
  -2")
status: In Progress
assignee:
  - '@preload-agent'
created_date: '2026-12-04T03:09:00Z'
updated_date: '2026-12-04T04:36:00Z'
labels:
  - crash
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
During a find-harness run on linuxlt (TASK-0515's checks), OST crashed right after the background preload of Calendar, the pre-join and the call window that #203 added 3 s after the chat list shows. The log had MeetingForm errors, then "Model size of -2 is less than 0". The base build crashed the same way once under qmlprofiler, so it may predate #203, but the preload makes it more likely.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The crash is reproduced (preload loop and harness runs) and its root cause found with a backtrace
- [ ] #2 The cause is fixed: the preload loop runs 50 rounds without a crash
- [ ] #3 A regression test covers it (--preload-loop harness, and a Rust test where a model is at fault)
- [ ] #4 The calendar, find, open-chat and keyed-update harness checks print the same lines as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce: a --preload-loop=<n> harness (make the call window, pre-join and Calendar in the background, destroy, again, switching chats meanwhile), find-harness runs under gdb on linuxlt.
2. Find what prints "Model size of -2" (QT_MESSAGE_PATTERN backtrace, then a run with every Repeater tagged).
3. Backtrace the crash; fix the cause; keep the loop as the regression check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- "Model size of -2 is less than 0" is CloudPicker.qml's timeline scrubber: `Repeater { model: Math.ceil(scrub.height / 68) }` while the picker (inside MeetingForm, inside Calendar) is made and its height is still below the channel's margins. Found with QT_MESSAGE_PATTERN backtraces (QQuickRepeater::setModel from a binding during QQmlObjectCreator::finalize of the incubating Calendar) and a run with every Repeater logging a negative model. Qt 6.10 rejects a negative count (QQmlListAccessor::setList sets the model invalid, count 0), so the warning itself is harmless: now clamped at 0.
- --preload-loop=50 (debug harness build of main + the loop, spatest, linuxlt load 7-15): 50 rounds, no crash, no MeetingForm errors.
<!-- SECTION:NOTES:END -->
