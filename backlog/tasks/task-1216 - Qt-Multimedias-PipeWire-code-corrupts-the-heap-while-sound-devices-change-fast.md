---
id: TASK-1216
title: >-
  Qt Multimedia's PipeWire code corrupts the heap while sound devices change
  fast
status: To Do
assignee: []
created_date: '2026-12-26T13:04:00Z'
updated_date: '2026-12-27T14:54:00Z'
labels:
  - audio
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On linuxlt (2026-12-26, run spin1202u, QT_AUDIO_BACKEND=pipewire, Qt 6.10.2, 3 loops loading and unloading null sinks through every start) 2 of 30 starts ended in "free(): chunks in smallbin corrupted" (r63, r69, exit 139), right after Qt's "spaVisitChoice: parse error" lines; r69's stack: QTimer::timeout into libQt6Multimedia. Qt's PipeWire backend is the one OST keeps (TASK-1202).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Whose bug it is: a small Qt program with QMediaDevices only, the same churn, under valgrind or ASan, on the Mac VMs' private PipeWire; the result in the notes
- [ ] #2 The churn rate it needs is measured; one device change every 30 s (what a person does) is tried on its own
- [ ] #3 Newer Qt than 6.10.2 checked for a change in that parser (the AppImage and the Flatpak carry their own Qt); nothing filed upstream before the coordinator has read it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26, linuxlt, run spin1215 (Qt Multimedia 6.10.2, a private PipeWire, the same 3 churn loops). tiny1216 (QMediaDevices and its change signals only) under valgrind's memcheck:
- The setup's proof first: z, tiny1216-stale with one deliberate write to freed memory, came out red.
- q, runs of 60 s (valgrind files r2 to r6 in out-15): 6 invalid reads in every one (6 contexts; 768 errors in r6). Sizes 8, 8, 8, 8, 4 and 1 at libQt6Multimedia.so.6.10.2 offsets 0x498191B, 0x498192D, 0x498199D, 0x49819B0, 0x49819F3 and 0x4981A11, each called from PipeWire's loop thread (libpipewire-module-protocol-native <- libspa-support <- libpipewire-0.3).
- Every one reads a block freed by __run_exit_handlers from exit() at the program's end. Example: 112 bytes into a 208-byte block that libQt6Multimedia allocated through QArrayData::allocate at 0x49820A2, itself from a PipeWire callback. So Qt Multimedia's PipeWire thread still delivers device events while exit() frees the data they go to: a use after free at quit, not during the churn.
- valgrind found no invalid write and no corruption during the 60 s of churn. The smallbin corruption of r63/r69 (during the run, from a QTimer) is not reproduced by this program yet.
- No symbols yet: function names come from libqt6multimedia6's debug symbols in the next booked window.

2026-12-27, linuxlt, run spin1215h (OST itself, main f7136c081 with #1089, Qt 6.10.2 on Qt's PipeWire backend, the same 3 churn loops through every start), 300 starts:
- 10 crashed (exit 139) 0.2 to 3 s after their first log line: rounds 30, 31, 68, 111, 114, 148, 183, 192, 243, 295. Two (111, 192) end in "free(): chunks in smallbin corrupted", as r63 and r69 did. Five (30, 31, 68, 183, 243) jumped to an address outside any library, as a call through freed memory does. Three left no stack.
- 3 froze after their window's QML had started (rounds 27, 126, 167): not ready after 60 s, and SIGTERM wasn't taken within 10 s ("stuck outside its event loop"). Nobody read their stacks, because the script read only starts without any QML line. Whether it is the same corruption is open.
- The run before with the churn (spin1202v, 222 starts, another build of OST) had 1 crash and 1 start ended the same way.
- Next time: gdb on a frozen start too, and Qt Multimedia's debug symbols.
<!-- SECTION:NOTES:END -->
