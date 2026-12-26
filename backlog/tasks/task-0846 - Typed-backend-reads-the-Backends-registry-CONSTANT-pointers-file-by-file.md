---
id: TASK-0846
title: 'Typed backend reads: the Backends registry (CONSTANT pointers), file by file'
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-17T00:27:00Z'
updated_date: '2026-12-25T22:15:00Z'
labels:
  - qml
  - lint
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0842 measured four ways to read the Rust backends typed. The CONSTANT-pointer registry came out level against main: view creation of 45 moved files −0.90 % and of 15 untouched views −0.48 %, identical start-up medians, no null reads, +21,248 bytes. This task lands it and moves the files' backend reads onto it in small PRs, so qmllint checks every backend member and qmlcachegen compiles the reads. Main.qml keeps its ids (backend, chatBackend, callBackend, settingsBackend, filesBackend, appHostBackend, calendarBackend), and its own reads stay as they are. The experiment's code is on the local branch backends-constant (f6baee431, 4ce602c4f).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Files move in small PRs: each moved read becomes Backends.<member>.x, and the qmllint baseline is lowered for exactly those files
- [x] #2 qml_remote_image.mjs and the nonce test accept Backends.core calls as they accept backend's, with tests
- [ ] #3 Each PR shows, on a quiet box: no view of its files or of 15 untouched views slower beyond noise; qml_ready and first_frame at parity; a signed-in cold start to the chat list at parity (at least 20 alternating launches each); its binary and .deb sizes
- [ ] #4 Start-up prints no TypeError, null read or new QML warning (#590's check passes)
- [x] #5 desktop/src/backends_registry.rs registers a Backends QML singleton whose seven members (core, chat, call, settings, files, appHost, calendar) are CONSTANT pointers to the live backends, read from each backend's domain slot (backend_domain.rs; null once it is destroyed); Main.qml doesn't change and keeps its ids
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: PR 1 (#695): the Backends registry (desktop/src/backends_registry.rs over the backends' domain slots; no Main.qml change), tools/lint/backend_qmltypes.py describing it (singleton, pointer members, CONSTANT flags), the image and nonce checks knowing Backends.core, and the calls group's 10 files moved (AudioFlyout, AudioSettingsPane, CallsDialPane, RecordingConsent, VideoClipRecorder, VideoEffectsState, MeetingNotesPane, MeetingRecapsView, ChannelMeetingsPane, PaPane; qmllint 218 -> 17). Measured with all 35 files of the first set moved, on winpc against main: view creation pooled over 14 rounds level (moved -0.15 % per round, 95 % -1.9 to +1.6 %; controls -0.31 %), start-up level (qml_ready 580 vs 582 ms, first_frame 949 vs 946 ms), signed-in cold start to the chat list -0.4 % (95 % -2.0 to +1.2 %, 20 alternating each), null check clean, stripped +15,744 bytes, .deb -9,508 bytes. To go: the other three groups of that set (chat 10, files 7, teams 8 files; the moves are ready on task-0846-backends-registry), then the rest of the files.

2026-12-25 (ci, clean-up): local branches task-0846-backends-registry (da31a78bb, 25 files) and backends-constant (4ce602c4f) deleted with their worktrees: superseded on main by e36dc8e58 (144 more files read the backends through the Backends registry); e.g. ChannelWindow.qml, YourTeams.qml and WebApp.qml read Backends.* on main. Shas in the clean-up log.
<!-- SECTION:NOTES:END -->
