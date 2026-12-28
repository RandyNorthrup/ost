---
id: TASK-1202
title: OST's start can spin one core without ever showing its window
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-26T08:06:00Z'
updated_date: '2026-12-26T20:39:00Z'
labels:
  - bug
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen once, in slot s1138b on 2026-12-26 (testpc1's WSL, WSLg), with the test-harness build be65f3dcb (sha256 38a444fe..., CI run 51664170391): the second OST in the same session (profile s11383, started 07:47:49 UTC, 4 s after the first, profile s11381; each with its own XDG_CONFIG/DATA/CACHE/STATE_HOME). Its backend ran (Trouter connected, chat list read, overview loaded at 07:47:57), but QML never ran: 0 "qml:" lines in its log, its --rc-commands file never read, its window never usable. The unit used 7 min 29.497 s of CPU over 7 min 29.453 s of wall clock (one core all the time; the first OST used 4.3 s over 6 min), ignored SIGTERM at 07:53:48 and was killed by systemd with SIGKILL after 90 s ("Failed with result 'timeout'", 207.6M memory peak against the first's 357.5M). Nothing in its log says why.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cause named with a stack: the spinning OST's threads read while it spins (gdb or eu-stack), the main thread's stack in the notes
- [x] #2 Fixed, with a test that fails without the fix
- [ ] #3 N starts in a row without a hang under the conditions that showed it (N from the rate found)
- [x] #4 SIGTERM ends OST within a few seconds even when its main thread is stuck before or outside the event loop, with its own test
- [x] #5 Quitting while a sound device comes or goes never ends in a crash
- [ ] #6 OST's sounds and device lists keep working through hot-plug, a changed default and a restarted sound server; the saved speaker is used again once it's back; a ring never holds the main thread for more than 200 ms, also with a stopped server (not met yet: with PipeWire stopped a ring held it ~2.5 s on both backends, 2026-12-26 t=105; met only once the device list's wait on the main thread is fixed, its own task)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Cause: forced reproduction with Qt's symbols (done); OST's own hang before/after on linuxlt (done: f variant 2/2).
2. Fix: Qt's first audio device list made in main() after QGuiApplication, before the backend and the window's load, timed by a guard thread (8 s). The first start that stalls starts OST again once (instance socket released, the installed path, the same arguments with the link and --autostart, the user's Qt variables and the activation token restored, the marker out of the environment, no restart after a quit signal, CLOEXEC descriptors). A second stall: no third start; logged, the desktop told once over D-Bus, the notice withdrawn when the list is back. SIGTERM guard (10 s) with its CI test. A test banning Qt audio sinks and sources.
3. Qt's own choice of backend stays: its PulseAudio backend never recovered after pipewire-pulse restarted (linuxlt, 2026-12-26: no sound from t=51 to the end), and aborts on an unreachable server.
4. Tests: a harness stall switch (attempt 1; attempts 1+2; SIGTERM during the stall; link/--autostart and /proc fds across the restart) in tools/ci/audio-start-test.sh; drills: guard off, marker kept, arguments dropped. Proof: the forced gdb run, sp as the baseline.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Hypothesis (2026-12-26, not yet the cause; the stack decides): caller 3's log has "pw_core_sync timed out" (Qt Multimedia's PipeWire audio, QAudioContextManager::syncRegistry, 3 s limit) between 07:47:53.49 and 07:47:57.08, and never reaches "qml: BANNER devices" (NotificationBanners.qml's sound outputs), which caller 1 prints at once. Qt 6.10.2 to dev: QAudioDeviceMonitor::getDeviceLists() loops `for (;;)` calling syncRegistry() until every pending node's EnumFormat future is finished, with no limit; on the main thread inside engine.load, before app.exec(), so the SIGTERM pipe is never read. Backend.start() (Main.qml Component.onCompleted; it starts hid_telephony and hfp_calls) logged only at 07:53:49.6-07:53:50.5, within a second of caller 1 being stopped at 07:53:48: a pending record for one of caller 1's audio nodes going away would end the loop. Kept logs: the message is in 1 of 1185 OST logs with stderr (this one); testpc1's journal since 12-22: 1 timeout in 72 OST unit starts; testpc2's since 11-27: 0 in 723.

Status 2026-12-26 08:50 UTC: cause very likely, the stack is still outstanding. Qt Multimedia's PipeWire backend: QtPipeWire::QAudioDevices::QAudioDevices() (src/multimedia/pipewire/qpipewire_audiodevices.cpp) calls QAudioDeviceMonitor::getDeviceLists() (qpipewire_audiodevicemonitor.cpp), whose for(;;) around QAudioContextManager::syncRegistry() (qpipewire_audiocontextmanager.cpp, 3 s per sync, then "pw_core_sync timed out") has no limit. The same in Qt 6.10.2 (testpc1, linuxlt: libqt6multimedia6 6.10.2-2 with PipeWire 1.6.2, WirePlumber 0.5.13; the build links the system Qt), 6.11.x (the 0.6.8 Flatpak: org.kde.Platform 6.11), 6.12.1 (the 0.6.8 AppImage, fetch-qt.sh) and dev. In OST the constructor runs during engine.load, at Main.qml's MediaDevices { id: ringDevices } (not in a Loader), before Backend's Component.onCompleted. Workaround being weighed: QT_AUDIO_BACKEND=pulseaudio when a Pulse server answers (only Qt's own lists and playback use it; calls use cpal). Same message elsewhere: https://discuss.cachyos.org/t/fix-quickshell-noctalia-shell-freezing-on-startup-pw-core-sync-timed-out/34064 and https://riverbankcomputing.com/pipermail/pyqt/2026-April/046455.html . A Qt report is drafted, to be filed by hand once a reproduction and the stack are in.

Status 2026-12-26 10:35 UTC: cause shown with a stack. Forced (gdb makes one record's pw_core_sync fail once, Qt 6.10.2 with symbols): 3 of 3 starts of a 20-line QMediaDevices program never return; Qt's QAudioContext thread at 100%, the main thread in pw_thread_loop_lock <- CoreEventDoneListener::asyncWait <- syncRegistry <- getDeviceLists (qpipewire_audiodevicemonitor.cpp:515) <- QAudioDevices ctor. OST itself (be65f3dcb, linuxlt): with pipewire-pulse stopped before the start, 2 of 2 starts hang with no window (main thread QSemaphore::tryAcquire <- QPlatformAudioDevices::create, pw_core_sync timed out x8, SIGTERM ignored) until pipewire-pulse continues; with device churn alone 0 of 89. Qt's PipeWire backend also crashes at exit under device churn (16 in 3248 starts of the small program; a static map destroyed before its thread stops); the PulseAudio backend 0 in 4501. Fix on branch task-1202-pulse-backend (local, box run queued): QT_AUDIO_BACKEND=pulseaudio when the user set none and a Pulse socket is there; a chosen speaker counts only while PipeWire's list still names it; SIGTERM not taken by the main thread within 10 s ends OST (tools/ci/quit-signal-guard-test.sh); a test bans QAudioSink/QAudioSource in OST (Qt's Pulse sink aborts if started right after the server restarts). Qt reports drafted (4), to be filed by hand.

Status 2026-12-26 12:30 UTC: AC #5 ticked: exit_without_static_teardown() (desktop/src/main.rs) _exits after the teardown, so Qt's static teardown never runs at quit; today's exits on linuxlt: s and sp quits exit 0 through hot-plug, a changed default and a restarted sound server.
Pulse switch dropped: Qt 6.10.2's Pulse backend went silent for good after pipewire-pulse restarted (17 x "Invalid PulseAudio context: Failed"); with forced PipeWire (sp) the saved speaker came back at t=85 and ring-to-stream was 0.02-0.04 s. Both s and sp held the main thread ~2.5 s at t=105 (pipewire stopped) through audioDevices() callers: its own task.

Built so far (#1070, head 4df343101): Qt's first audio device list is made first at start and timed (desktop/src/audio_start.rs): after 8 s the first start starts OST again once with the same arguments; a second stall waits, tells the desktop once, and opens when the list is back; a marker OST doesn't know counts as the last attempt. Launches handed over in the stall go along to the restart (a Teams link, a window asked for), and a start that is the restart for another account stays one after it. SIGTERM/SIGINT/SIGHUP end OST within 10 s with its main thread stuck, also with its stderr a full pipe. #1: the stack is above (10:35). #2: tools/ci/audio-start-test.sh (app-steps step 17), red with the guard off, the marker kept, the arguments dropped, a second restart allowed and the handed-over lines left out; the account mark's unit test red without it. #4: app-steps step 16 (SIGTERM with the main thread stuck). #3 waits for the many-starts run on linuxlt; #6 stays open (the ring and device list work in their own tasks).

AC #3, s1202v (linuxlt, 2026-12-26 19:53-20:35 UTC): measured on 16a01dbcf; 221 of 222 starts ready under 3 device-churn loops, load 5-37 (1-min); 1 hang not decided (load 15-37): main thread in wait4, as in the WebEngine user-namespace check's hang (its own task); the child's own stack wasn't read. Later heads differ only in the pass-on of kept launches (2cd97a3f4), which a start without a running OST doesn't reach. #3 stays open: the churn loops make most of the load themselves, so the answer is a 300-start run under the same churn on a build with both fixes (this one and the user-namespace one), stacks of the main thread and every child taken on any hang.
<!-- SECTION:NOTES:END -->
