---
id: TASK-1372
title: OST can crash while you read a channel (a fault in Qt before 6.12)
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-28T02:06:00Z'
updated_date: '2026-12-28T02:25:00Z'
labels:
  - bug
  - channels
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt's compiled JavaScript has a fault, QTBUG-151325, fixed in Qt 6.12 and not in 6.10 or 6.11: a named property set (`root.marks = ({})`) leaves a raw bool where the garbage collector expects a value. A block with a variable of its own that a closure uses, right after the set, saves it, and when a collection starts there the process crashes. The same where a `for (let i ...)` round ends with the set.

OST has the order in one place, in released versions too (0.6.9, 0.6.10 and 0.6.11 looked at): the timer in ChannelPosts.qml that marks a channel's posts as read once they were on the screen for a second. It should be rare, as a collection has to start at one exact spot; no report of it is known.

Found through a crash of the QML test runner in a cloud run of TASK-1359's tests.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Marking a channel's posts as read works as before and can't crash this way: the same test crashes with the old loop when the collector runs often, and passes with the new one
- [x] #2 A lint finds the order in the bytecode of all of the app's QML and JavaScript and the QML tests, and fails when it can't read that bytecode
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The closure in the timer's loop becomes a function of its own, small enough for a 0.6 port.
2. A test of what the timer does; none covered it.
3. The scan that found the place becomes a lint, with tests of its own.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ChannelPosts.qml: `postOf(id)` is a function of its own, so the loop's `id` is no variable a closure uses.

tst_channel_posts_marks_read.qml (new): the post on the screen has its replies marked read to the newest after a second, another one only once you scroll to it. Green on Qt 6.10.2 with DejaVu Sans, with DejaVu Sans Mono and with no font, and on 6.11.2. With QV4_MM_AGGRESSIVE_GC=1 and QV4_JIT_CALL_THRESHOLD=0 (6.11.2): the old loop crashes the test runner, 2 of 2 runs (exit 139), the new one passes. That takes half a minute, so CI runs the file the normal way and the lint keeps the order out.

tools/lint/qml_accumulator.py reads what qmlcachegen prints of every function (QV4_SHOW_BYTECODE) and follows the jumps from each SetLookup to the next instruction that saves the accumulator. 1,280 files, 109,586 functions, none left; main's ChannelPosts.qml is found at line 479. It reads the output of Qt 6.10.2's and 6.11.2's qmlcachegen. A file whose bytecode is missing, has fewer functions than the source or another form fails. Its two bad examples each crash the test runner on both versions with the collector running often, the good one doesn't. About 30 s on four cores.

The other way out, Qt's own fix, isn't OST's to take: the Flatpak's runtime and the distributions bring their Qt. The lint goes once OST needs Qt 6.12.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST can't crash any more at the one place where it met a fault of Qt before 6.12: marking a channel's posts as read while you read it. A lint reads the bytecode of all of OST's QML, so that the order doesn't come back.
<!-- SECTION:FINAL_SUMMARY:END -->
