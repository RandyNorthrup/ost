---
id: TASK-0842
title: 'Typed backend reads through a Backends singleton: four designs measured'
status: Done
assignee: []
created_date: '2026-12-15T18:35:00Z'
updated_date: '2026-12-17T00:27:00Z'
labels:
  - qml
  - lint
  - perf
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Experiment after #408/#621/#623 (TASK-0664's follow-up): could the files read the Rust backends typed (qmllint checking every member, qmlcachegen compiling the reads) through a singleton instead of Main.qml's ids (backend, chatBackend, …)? Four designs were built and measured against main on winpc. Three left something slower than main; the fourth, a Rust registry with CONSTANT pointer members, came out level everywhere, and the migration goes ahead on it (follow-up task).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
All on winpc (quiet, booked; release + test-harness builds with the measurement-only --create-bench hook, copied in under wslbuild.winpc), against main at the same base. "Controls" are 15 views whose backend reads weren't moved (ChannelEditDialog, TagDialog, AppRail, PeopleView, MembersView, MeetView, AttendanceView, DetailsPane, KeyboardShortcuts, TeamActionDialog, RequestsView, AudioRecapPlayer, WhoReacted, OofPage, AddPeopleDialog); "moved" are the 45 files whose reads became `Backends.<member>.x`. Medians per view over rounds; sign test over views (equal medians left out).

1. Prototype (local branch proto-backends-singleton, 02b18aecd): a QML singleton that makes the backends itself; Main.qml keeps their names as root properties pointing at it.
   - Stripped binary: +6,912 bytes.
   - Start-up (no account): level.
   - Signed-in cold start to the chat list: +3 % at n = 8 (not enough launches to tell).
2. Batch 7 in full (local branch backends-singleton, 9f5f9bae3): the singleton plus all 45 files' reads moved, Main.qml's 803 reads too.
   - Stripped binary: +24,320 bytes.
   - Moved files: −0.3 % (level).
   - Controls: +1.4 %, 10 of 11 slower, p = 0.012. Slower views the change didn't touch.
   - Start-up: qml_ready −2.1 %, first_frame −1.5 %.
   - Signed-in cold start to the chat list: n = 30 each, mean −0.3 % (95 % interval −6.6 to +6.1 %).
3. Hybrid (local branch backends-hybrid, 2e3485c6b): Main.qml keeps its ids; a QML singleton (desktop/qml/Backends.qml) has typed writable members (`property ChatBackend chat: null`, …) that a binding on Main.qml's last object sets once (bindings run last object first, so it lands before any reader).
   - Stripped binary: +12,160 bytes.
   - Controls: level (geometric mean of medians +0.13 %; per-round totals −0.06 %, 95 % interval −0.90 to +0.78 %).
   - Start-up (20 each): qml_ready 584.5 vs 584.5 ms, first_frame 946.5 vs 948.5 ms (+0.2 %).
   - Null check (a full signed-out start-up of each): 0 TypeErrors, no null reads.
   - Moved files: +1.46 % (geometric mean of medians), 28 slower, 9 faster, 8 equal, p = 0.003. Each read of a writable member subscribes the binding to that member's notify signal, which is the likely cost.
4. CONSTANT-pointer registry (local branch backends-constant, f6baee431 and 4ce602c4f): a Rust (cxx-qt) QML singleton `Backends` (desktop/src/backends_registry.rs) whose members are CONSTANT pointer properties (core, chat, call, settings, files, appHost, calendar). A binding on Main.qml's last object calls `Backends.adopt(…)` once with Main.qml's backends; Main.qml keeps its ids. The bridge declares the backends as plain `extern "C++"` types. Declared with `#[qobject]` in an `extern "C++Qt"` block, cxx-qt made each backend's upcast/downcast glue a second time and the link failed on duplicate symbols.
   - Stripped binary: +21,248 bytes.
   - Controls: level. Geometric mean of medians −0.48 % (10 faster, 2 slower, 3 equal); summed per round −0.25 % (95 % interval −1.09 to +0.59 %), 20 rounds.
   - Moved files: −0.90 % (24 faster, 13 slower, 8 equal, p = 0.10); summed per round −1.2 % (−4.0 to +1.6 %), 6 rounds.
   - Start-up (20 each): qml_ready 583.5 vs 583.5 ms, first_frame 946.5 vs 946.5 ms.
   - Null check (a full signed-out start-up): 0 TypeErrors, and no warning that main doesn't print.
   - CONSTANT members have no notify signal, so a read subscribes its binding to nothing. That was the hybrid's likely cost, and it's gone here.

Verdict: design 4 is level in both groups, so the reads migrate file by file on it (the follow-up task). Designs 1–3 are shelved. The experiment branches stay local; the essentials are above.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Four designs measured on winpc against main (view creation of 45 moved files and 15 control views, start-up, null check, size). The prototype, the full batch 7 and the hybrid each left something slower (signed-in chat list +3 % at n = 8; controls +1.4 %; moved files +1.46 %, p = 0.003). The CONSTANT-pointer registry (desktop/src/backends_registry.rs, adopt() from Main.qml's last object) was level in both groups (controls −0.48 %, moved −0.90 %), with identical start-up medians, no null reads and +21,248 bytes. The reads migrate file by file on it; the experiment branches stay local.
<!-- SECTION:FINAL_SUMMARY:END -->
