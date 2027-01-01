---
id: TASK-1137
title: >-
  A damaged install whose Main.qml does not load: OST says so and quits, instead
  of running on with no window
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-25T05:22:00Z'
updated_date: '2026-12-27T20:46:00Z'
labels:
  - desktop
  - startup
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When Main.qml (or a file it needs) does not load, for example after a damaged or half-finished install or update, the release build prints Qt's error to its log and then keeps running with no window: the user sees nothing open. Because that process holds the single-instance socket, every later start hands its launch to it and quits, so nothing opens on a second start either, or from the launcher, a Teams link or autostart, until the process is killed or the user logs out. Found with TASK-1136, which makes test-harness runs quit at once with status 7 on the same signal (QQmlApplicationEngine::objectCreationFailed) but left release builds as they were.\n\nProposal: use the same hook in every build. On a load failure OST writes the file and Qt's errors to its log, shows a desktop notification through the notification service it already uses ("OST could not start: part of its installation is missing or damaged. Reinstall OST.", with the log's path), releases the single-instance socket and quits with a non-zero status, so a second start tries again instead of handing over to a process with no window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A release build whose Main.qml does not load quits within a few seconds with a non-zero status, after logging the file and Qt's errors
- [x] #2 The user is told: a desktop notification says OST could not start because its installation is damaged, and where the log is
- [x] #3 The single-instance socket is released, so the next start loads again instead of handing its launch to a process with no window
- [x] #4 A test makes Main.qml fail to load in a release-like build and checks the exit status, the log line and that a second start runs on its own
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Use the harness's hook for a top-level file that doesn't load (TASK-1136) in every build
2. Log the file and Qt's errors, give up the single-instance socket, tell the desktop, quit with 7
3. A test on a build like the release's, run by the package tests, with a drill for each step
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built by a Claude cloud machine, read and landed 2026-12-27 on top of TASK-0801.

#1: a build like the release's (no test harness, the system's Qt) with a cut-off FileDialog.qml, which Main.qml needs: every start quits by itself with status 7, in about a second. OST's log names Main.qml and Qt's error with the file, line and what is missing.
#2: one notification: "OST could not start: part of its installation is missing or damaged. Reinstall OST." and "Log: <path>". OST waits for the server's answer (at most 3 s) and doesn't take it back.
#3: the single-instance socket goes before the notification is sent. A second start, one with the session, one with a Teams link and one made while the first still waits for a silent session bus each run by themselves.
#4: desktop/packaging/test-load-failure.sh, run by the package tests on the installed .deb and .rpm (test-installed-app.sh). Nine drills in one build, each red at its own check: no quit, socket kept, status not set, nothing logged, Qt's errors left out, told before OST takes its notifications away, too short a wait for the answer, no limit on it, and a watch that stays after the window has loaded (--glue-test).
Who is told, measured on the rebased commit with a stand-in for the notification service (cloud run 1137d): a user's start, one with the session and one with a Teams link send exactly one notification each; --check-web and a harness run quit with 7 and send none. Three more drills: nobody is told (the script goes red at "not the one notification"), harness runs tell too and --check-web tells too (the stand-in gets one each time).

A slow start can't set it off: there is no time limit in it (by reading). Tried as well: a start that shared one core with eight busy loops had its window after 7 s (5 s at most without them), logged no failure, took a second launch and ran on until it was stopped after 240 s.
The exit status when more than one applies: a top-level file that didn't load wins with 7, in every build; else a harness run keeps the status its QML ended it with (TASK-0801). 7 is also a harness run whose own mode file didn't load: the log tells them apart ("didn't load; quitting" or "HARNESS-MODES FAILED"). In a release build 7 has only the one meaning.

Not verified: that the notification stays on a real desktop after OST has quit (a look on linuxlt is written down in the list of next looks); a damaged AppImage or Flatpak (the test needs a build that uses the system's Qt).

A session bus that takes connections and never answers (2026-12-27, the Ubuntu 26.10 package job of #1184, run 52159944448): on a system with PipeWire, OST doesn't get as far as its window's load there. Qt makes its audio devices before that, PipeWire's client asks the session bus for realtime priority, and that wait has no limit: 111 s until the test stopped it, and `pw-cli info` alone was still waiting after 151 s (libpipewire 1.6.8). So the damaged install isn't told then, and an undamaged OST doesn't open either; the wait is older than this task (desktop/src/audio_start.rs starts OST again once, then waits). With QT_AUDIO_BACKEND=pulseaudio Qt's list is there in 0.9 s on the same bus (Qt 6.11.2), so the test uses that for its last part and checks what it is about: the socket is free before OST waits for the bus, and OST quits.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
When OST's window can't be loaded, as after a damaged install, OST now writes what is missing to its log, gives up the single-instance socket, says so in a desktop notification and quits with status 7, instead of running on with no window and taking every later launch. A slow start can't set it off, and nothing that fails after the window has loaded does either. desktop/packaging/test-load-failure.sh checks it on the installed packages.
<!-- SECTION:FINAL_SUMMARY:END -->
