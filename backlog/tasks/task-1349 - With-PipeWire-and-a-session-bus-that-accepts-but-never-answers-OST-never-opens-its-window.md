---
id: TASK-1349
title: >-
  With PipeWire and a session bus that accepts but never answers, OST never
  opens its window
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T20:49:00Z'
updated_date: '2026-12-28T06:31:00Z'
labels:
  - desktop
  - bug
  - rust
  - audio
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST makes Qt's audio device list before it loads its window (desktop/src/audio_start.rs, TASK-1202). On a system with PipeWire that makes a PipeWire client, whose realtime module asks the session bus for realtime priority and waits for the answer with no limit. When the bus takes connections and never answers, OST never gets to its window. Its notice that it waits for the sound service can't be shown either: it goes over the same bus.

Measured 2026-12-27:
- Ubuntu 26.10 package job of #1184 (run 52159944448, Qt 6.11.2, libpipewire 1.6.8): OST started itself again after 8 s, and the second attempt was still waiting after 111 s, when the test stopped it.
- Without OST, same versions: `pw-cli info 0` still waiting after 151 s; back in 23 ms with rtportal and rtkit off in its client.conf. A QML file that only reads MediaDevices: stopped at 15 s without an answer; 0.9 s with QT_AUDIO_BACKEND=pulseaudio (Qt 6.10 and later).
- desktop/packaging/stand_in_bus.py SOCKET silent is such a bus.

Two ways to look at: ask the session bus with a time limit before the list is made, and take PulseAudio when it doesn't answer; or make the list off the start's path, so that no hang in it, whatever its cause, keeps the window away (Qt makes the devices once per process, and every later use waits for that).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 On a system with PipeWire and a session bus that takes connections and never answers, OST's window is there within about 20 seconds
- [x] #2 A test shows it, and is red on the code before the fix
- [x] #3 A normal start isn't slower: measured before and after
- [x] #4 Written in the notes: whether the audio device list can be made off the start's path, and why it is done or not
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. main asks the session bus itself, with a time limit, before Qt starts (desktop/src/silent_bus.rs).
2. A silent bus: libdbus, which Qt and PipeWire's clients use, is told that there is none. It keeps the address it reads first, so the environment has the real one again for OST's own calls (zbus) and the programs it starts.
3. A silent bus: the keyring's store gets 2 s to open; until it has, it refuses as a locked one does (src/config/mod.rs).
4. Case 5 of tools/ci/audio-start-test.sh: OST's real window on a screen (Xvfb), a sign-in in the keyring, a silent stand-in bus. desktop/packaging/test-load-failure.sh no longer sets PulseAudio by hand.
5. Measure starts with a real bus, with and without the fix.
6. Read in Qt's source whether the list can be made off the start's path.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#4, read in Qt 6.11.2's source (qtmultimedia v6.11.2) and OST's on 2026-12-28, not measured:
- Can the list be made off the start's path? Not with Qt's public API.
- Qt makes the devices once per process (QPlatformMediaIntegration::audioDevices(), std::call_once); whoever asks meanwhile waits for it. OST asks first in main, before the window's load (ost_first_audio_devices, TASK-1202). Without that call, or with it on another thread, the GUI thread asks next: NotificationBanners reads the list just after the first frame. So the window would stop there instead.
- The object that keeps the list (QtPipeWire::QAudioDevices) gets its changes from the device monitor through its own thread. The monitor moves itself to the main thread; this object doesn't. Made on a thread without an event loop, it would never hear of a speaker plugged in later. Moving it needs Qt's private headers.
- Even with both solved, the first sound (a ring) would wait on such a bus for good. With PulseAudio the sounds work.
- So the bus is asked first, with a limit. A hang for another reason keeps what TASK-1202 built: one restart after 8 s, then the notice.

What waits, measured 2026-12-28 (the first fix, QT_AUDIO_BACKEND=pulseaudio for a silent bus, was not enough and never went to main):
- With it, on Ubuntu 26.04 (Qt 6.10.2, PipeWire 1.6.2, no screen): the audio devices were there after 5.1 s, but no window within 150 s. The main thread's stack at 20 s and 30 s: Backend::start, apply_audio_devices, pw_defaults::query, pw_context_new, PipeWire's realtime module, dbus_bus_get_private. The headset watch's thread waited for libdbus' lock beside it.
- Without PipeWire's realtime module the window came after 7.0 s, and with an address that names no bus after 1.8 s (3 of 3 each).
- On a screen it stops earlier. A small Qt 6.11 program with one window, on such a bus: on X11 QGuiApplication wasn't made within 11 s (no desktop name, GNOME, KDE, Xfce), nor on Wayland (GNOME, KDE); a start on GNOME still hung after 55 s. The tests without a screen (offscreen) couldn't show that.
- libdbus reads the bus' address at its first connection and keeps it (dbus-bus.c of 1.12.28, 1.14.10 and 1.16.2, read). The same small program with that first connection made to an address that names no bus: application and PipeWire context there after 8 to 195 ms on X11 and Wayland, and a program it starts still sees the real address.
- zbus, which the keyring's store connects with, has no limit for connecting either (zbus 6.9.0's source, read).
- DISABLE_RTKIT=1 also keeps PipeWire's clients off the bus (documented; tried with 1.6.8), but not Qt.
- So the bus is asked first, with a limit, and a silent one is kept from all three. For #4 that means: PulseAudio is no longer needed on such a bus.

The limit is 15 s, not 5 (2026-12-28), so #1 says 20 seconds now, not 10: a wrong "silent" costs a normal desktop its tray icon, screen reader and maybe its sign-in until OST's next start, and a slow bus at login is likelier than a dead one, where 10 s more cost little.

When the keyring hasn't opened in time, read in the code, not yet seen:
- A signed-in start shows the sign-in page, as with a locked keyring. The sign-in stays in the keyring and the file goes on naming it.
- Nothing looks again by itself once the keyring opens. The user starts OST again, or signs in once more; that sign-in is saved to the keyring if it is open by then, else kept in memory.
- Nothing of the account goes meanwhile: the clean-up for another account needs a readable one, and the web storage goes only after a sign-out.

Run of 2026-12-28 on Ubuntu 26.04 (Qt 6.10.2, PipeWire 1.6.2, 4 cores; the limit was still 5 s):
- #1: on a bus that never answers, with a sign-in in the keyring, the window came after 9.124 and 8.964 s on X11 and 8.996 and 9.128 s on Wayland. With 15 s: the next run.
- Four more starts found the stand-in bus' queue of connections full. They were told "silent" at once, not after the limit (window after 3.9 s, 1.9 s signed out, 1.8 s without a screen). Corrected: a full queue is tried again until the limit, so a slow bus at login gets its 15 s there too.
- #2: case 5 opened the window after 9 s with the fix and is red without either half of it (no window in 120 s). Without the whole fix there was no window in 40 s, on X11 and on Wayland; without the half for libdbus also with no screen. (The stand-in's queue was full in these starts. Case 5 has a bus of its own, which takes the connection.)
- #3, a working bus, 10 starts each in turn: window after 1.874 to 1.916 s with the fix (median 1.885), 1.871 to 1.906 s without (median 1.893). The bus answered the ask in 0.3 to 0.4 ms.
- A bus stopped for 3 s: it answered after 3.0 s, window after 4.9 s. One stopped for 8 s was taken for silent: window after 9.0 s, 7.0 s signed out. With 15 s it is waited for and used (the next run).
- OST ended 0.4 s after SIGTERM on each of these buses.
- One new unit test was red, a_keyring_not_open_yet_keeps_the_sign_in: its sign-in named no account, and for an unknown account the file stops naming the keyring on purpose (TASK-1027). The test has a known account now.
- Which page a signed-in start shows wasn't seen: the window's title is the same on both.

Second run of 2026-12-28, the same machine set-up, with the 15 s limit and the full queue tried again:
- #1: on a bus that never answers, with the sign-in in the keyring, the window came after 18.96 to 19.09 s in 8 of 8 starts (4 on X11, 4 on Wayland; 2 of the 8 with the bus' queue of connections full). The bus was called silent after 15.1 to 15.2 s each time. Case 5 of the start test: a window on the screen after 20 s, no restart.
- A bus stopped for 8 s, on X11, once with a free and once with a full queue: it answered after 8.0 and 7.9 s, window after 10.0 and 9.9 s, never called silent.
- A bus that works, one start right after those two: it answered after 99 ms, window after 2.0 s. Why it took 99 ms, not 0.3 to 0.4 as in the run before, wasn't looked into; that bus had just been stopped twice and had thousands of connections to clear.
- The page: on the bus that never answers all 8 starts showed Microsoft's sign-in page. (The machine has no keyring service, so its working bus showed the same page.) A bus that answers only after the 15 s wasn't run; what is said above about the sign-in coming back stays read in the code.
- All 7,050 tests pass. With the retry of a full queue taken out, exactly its two tests are red.
- OST ended 0.4 s after SIGTERM in all 11 starts.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's window comes on a desktop whose session bus takes connections and never answers: after about 19 s, measured on X11 and Wayland. Before there was none.

- main asks the session bus itself first, for 15 s at most (desktop/src/silent_bus.rs). A working bus answers at once and nothing changes: 1.87 to 1.92 s to the window with and without the change.
- A silent bus is kept from Qt and PipeWire's clients; OST's own calls and the programs it starts still have its address. The keyring gets 2 s to open and counts as locked until it has.
- The start test opens OST's real window on a virtual screen with such a bus (case 5), and unit tests cover a silent bus, a full queue and a queue that is worked off in time.

What it costs: with a bus that needs longer than 15 s, OST has no tray icon, no screen reader support and maybe no sign-in until its next start.
<!-- SECTION:FINAL_SUMMARY:END -->
