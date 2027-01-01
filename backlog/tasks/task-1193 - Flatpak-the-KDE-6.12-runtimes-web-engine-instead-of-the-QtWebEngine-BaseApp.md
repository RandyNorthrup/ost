---
id: TASK-1193
title: 'Flatpak: the KDE 6.12 runtime''s web engine instead of the QtWebEngine BaseApp'
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-26T05:15:00Z'
updated_date: '2026-12-28T01:17:00Z'
labels:
  - flatpak
  - packaging
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0983's comparison chose option (b): Flathub's org.kde.Platform 6.12 carries QtWebEngine 6.140.x itself, maintained by KDE's runtime team, and a runtime fix reaches users through flatpak update without a new OST release. The Flatpak bundle today copies io.qt.qtwebengine.BaseApp 6.11 into /app (QtWebEngine 6.11.3 with a Chromium resync, from one maintainer, on its last branch), so a web engine fix reaches users only with a new OST release. Move the Flatpak to the KDE 6.12 runtime and drop the BaseApp. It goes out only with a feature release, after the maintainer has agreed to TASK-0983's recommendation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Flatpak builds on org.kde.Platform and org.kde.Sdk 6.12 without io.qt.qtwebengine.BaseApp, and its QtWebEngine is the runtime's
- [ ] #2 release.yml's flatpak job writes the runtime's commit and its QtWebEngine version into the run's summary, in place of the BaseApp's
- [ ] #3 tools/ci/upstream-releases.sh watches the QtWebEngine version of KDE's 6.12 runtime against Qt's releases, in place of the BaseApp branch
- [ ] #4 The docs say where the Flatpak's web engine comes from (the licence note in the manifest, the notices, the Flatpak line of reproducible-builds.md)
- [ ] #5 The README or install docs and the changelog name the runtime the Flatpak then needs (org.kde.Platform 6.12)
- [x] #6 Installing the bundle where only the 6.11 runtime is installed pulls 6.12 without a manual step
- [x] #7 The bundle's file size and its installed size, before and after, are recorded
- [ ] #8 The new Flatpak passes the live checks: --check-web, H.264 and AAC, camera and screen share through PipeWire, a WebAuthn sign-in
- [x] #9 The runtime's web engine keeps Chromium's sandbox in OST's Flatpak: its renderer processes run under seccomp with no_new_privs, in namespaces of their own, without --no-sandbox, no worse than 0.6.8's BaseApp engine
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Stays not measured in this task's live slot, to do before the feature release with the 6.12 Flatpak goes out:
  - OST's own camera in the Flatpak, through the Camera portal: measured only if OST already holds the portal's yes, because its KDE dialog may not be answered or pre-set.
  - A 1:1 call in the Flatpak between test accounts: H.264/AAC in a call, OST's own camera and share.
  - A passkey sign-in in the Flatpak: no passkey is registered on any Microsoft account; the slot only reads what the WebAuthn API answers without a key, on a local page.
  - A normal start of the Flatpak on KDE: OST binds its global call keys through KDE's GlobalShortcuts portal, which may ask.

- Trial 5 (GitHub run 51918681054, 2026-12-26 07:58–08:45 UTC, this branch's code f811bcf4f on the fix for the identity broker plugin's install path with cargo's new build folders, in the freedesktop-26.08 builder image; trials 1–4 failed on the build pipe, C++17 against 26.08's Abseil, -isystem /usr/include under GCC 16 and the plugin's install path): green, 41 build minutes.
  - #1: built on org.kde.Platform/Sdk 6.12 (commit 03b61ebf8fe6…, 2026-12-25 22:05 UTC) without the BaseApp; 0 libQt6WebEngine files in /app; the runtime's QtWebEngine 6.140.1; 160 spell-check dictionaries; licence files present; a 30 s start and quit exits 0 with no missing library, plugin or QML module; --check-web ok (QtWebEngine/6.140.1, Chrome/140; H.264 and AAC "probably"); TLS library and no-test-support checks ok.
  - #6: on a machine with only org.kde.Platform 6.11, `flatpak install --bundle` pulled org.kde.Platform 6.12, its Locale, and 26.08's GL.default and codecs-extra by itself.
  - #7: bundle file 85,673,976 bytes (0.6.8's: 146,100,064); installed app 404,574,282 bytes (0.6.8's on 6.11: 507,199,166), `du -sb` of the app deployment's files/ folder; `flatpak info` on linuxlt (slot ci1193) gives 540.4 MB "Installed", the whole deployment as Flatpak counts it. Runtimes from Flathub: org.kde.Platform 6.12 571.8 MB download, 1.5 GB installed (6.11: 413.3 MB, 1.1 GB).

- Dictionaries: the module stops the build under 100 converted (trial 5: 160), and copies the SDK's licence files of the dictionaries (freedesktop-sdk's components/dictionaries.bst installs LibreOffice's README/COPYING/licence files; in org.kde.Sdk 6.12 they are under /usr/share/licenses/freedesktop-sdk/dictionaries, 63 folders and a README) into /app/share/licenses/io.github.RandyNorthrup.ost/hunspell-dictionaries; the build stops if the SDK has none. The notices name the upstream (git.libreoffice.org/dictionaries). That folder read on 2026-12-26 from Flathub's org.kde.Sdk/x86_64/6.12 commit 5cf4fed44bfc (its OSTree objects over HTTPS, without installing): the recipe's own path, /usr/share/licenses/dictionaries, isn't there, since freedesktop-sdk puts its licence files under a folder of its own.
- Wording: "the 0.6 releases" for what the bundle carried before (README, SECURITY.md, the manifest, flatpak-web-engine.md, vex/README.md).
- #9: KDE's qt6.12 recipe (invent.kde.org packaging/flatpak-kde-runtime) carries the same patch/chromium-flatpak-add-initial-sandbox-support.patch as the BaseApp 6.11 recipe; read from the recipes, not measured. QTWEBENGINE_DISABLE_SANDBOX=1 in the manifest is only in the ost module's build environment (the build's own tests), not in finish-args.

- Live slot ci1193 (linuxlt, KDE Plasma Wayland, 2026-12-26 11:05:05–11:06:14 UTC; trial bundle sha256 3f3811b5…, runtime commit 03b61ebf…; own installation, removed after, Randy's installations and OST's permissions read back the same):
  - --check-web ok with QtWebEngine 6.140.1, H.264 and AAC "probably"; on a local page in OST's sandbox (no QTWEBENGINE_DISABLE_SANDBOX): H.264 320x240, 93 frames decoded, 0 dropped; AAC decoded, 1 s at 48 kHz.
  - #9: the renderer runs with Seccomp 2 (2 filters), NoNewPrivs 1, in a pid namespace of its own one level below OST's sandbox (NSpid depth 3 against OST's 2), without --no-sandbox; the zygotes and the utility process also have Seccomp 2 and NoNewPrivs 1. Read from /proc on the host every 0.5 s while the page was up; only the engine processes of this installation counted.
  - Not measured: the camera (OST has no Camera permission and its dialog isn't answered by a script), screen share in the engine (the probe didn't turn on Chromium's PipeWire capturer, so it looked for X11), a WebAuthn sign-in (no authenticator), a 1:1 call and a normal start; #8 stays open.

- 2026-12-26 ci1193e (linuxlt 20:46:05-20:48:10 UTC, leg 2 alone, load 0.6-2.5): control LIVED (exit 0, load and blank-alive printed, flatpak-portal activated on the private bus with its environment private): leg 2's crash question is answered. as-ost: 0 cameras, NotFoundError at low load; OST's own start lists no camera under the private portal; whether it asked the Camera portal isn't known (the monitor's counts weren't split by mode), so it isn't a finding yet and nothing is ticked. pipewire-camera: NOT MEASURED: the control picture for the mode never worked (the mock portal logged nothing and its AccessCamera Response never arrived; the mock broadcast its Response where xdg-desktop-portal sends it to the caller alone). After-state equal to before; muted throughout.

- Call audio and device choice in the Flatpak (code read, 2026-12-26): OST's call audio goes through cpal's PipeWire host, not through PulseAudio, so PULSE_SOURCE and PULSE_SINK do not move a call's microphone or speaker (they reach only Qt's own sounds, such as the ringtone). Devices are chosen by name through OST's own setting; OST_MIC_DEVICE and OST_SPEAKER_DEVICE select them too and are read in release builds (desktop/src/backend.rs, apply_audio_devices). So a Flatpak user picks call devices only in OST's settings, not with PULSE_* variables; any test that routes OST's call audio must set OST's devices and prove the streams' placement.

- Live slot ci1193f (2026-12-27 00:02 UTC, linuxlt, trial bundle on KDE 6.12, own installation; private session with a mock camera portal answering on the caller's path):
  - Portal gate passed: AccessCamera answered (Response 0), OpenPipeWireRemote handed out, one frame of the fixture camera read through that fd. Control lived; flatpak-portal's environment read as private.
  - Scope: OST's own camera (calls, preview, recorder) doesn't go through Chromium; in the Flatpak it always uses the Camera portal (src/calling/camera_pw.rs, OST_CAMERA_PORTAL in docs/desktop.md). What was measured is Qt WebEngine's camera, i.e. web pages inside OST that ask for one themselves.
  - (a) Known limit, now measured: as built (as-ost), the web engine makes no AccessCamera call and lists 0 video inputs (NotFoundError). Chromium finds cameras by opening /dev/video* (desktop/src/media_gate.js), which the Flatpak doesn't give. Only hosted third-party apps with Teams' Media permission get through media_gate.js for video (WebApp.qml, app_host.rs device_origin_allowed); sign-in and OST's own views don't need a page camera. Priority low.
  - (b) With WebRtcPipeWireCamera on, one AccessCamera call (Chromium-style token) got Response 0 and the PipeWire remote, and the web engine still listed 0 video inputs. To be traced once with Chromium's PipeWire logging in a later quiet slot; if Qt's build doesn't have the PipeWire camera, this note will say so and it stops there.
  - Not measured on 6.11. The same manifest gives no /dev/video there either and 6.11's web engine also opens V4L2, so (a) is the same on 6.11 and isn't a reason against the move to 6.12; (b) wasn't tried on 6.11.
  - The H.264/AAC errors in ci1193b-f come from those runners not copying the clip files (404 from the local server); ci1193 with the same runtime and clips played H.264 and decoded AAC. The next kit copies the clips.

- Live slot ci1193call (2026-12-27 12:45 UTC, linuxlt, the harness build signed in as a test account, then the release build put over it with `flatpak install --or-update`): no call was made. The run said "the release build didn't accept the stored sign-in"; that was the runner's fault, not OST's. It waited for a copy of OST's log that the start script makes only once OST has ended, so while OST ran it could never see "registration succeeded". What the run does show: the sign-in's file (24,772 bytes, mode 600) and the profile's 136 files are the same before and after the update, and the two builds differ only in the Flatpak manifest and the build script. Whether the release build registers on that sign-in isn't measured yet; the slot is repeated on 2026-12-28 with the live log read.

- Live slot ci1193g (2026-12-27 14:05 UTC, linuxlt, trial bundle on KDE 6.12, private bus, PipeWire and permission store; every side logged), the web engine's camera with WebRtcPipeWireCamera on:
  - Leg A (no entry in the permission store) and leg B (the desktop's own portal, the store says yes): Chromium's WebRTC asked the portal, got the PipeWire remote, and logged that it found the fixture camera and that listing the PipeWire cameras was complete. WirePlumber gave the client all rights in leg B. Qt's build has the PipeWire camera, then.
  - The page still listed 0 video inputs and getUserMedia ended with NotFoundError in both legs. The page asked once. Whether it asked too early or Chromium's own list drops the camera isn't known; ci1193h asks again (at once, at 5 s, at each devicechange, at the end).
  - H.264 and AAC play in both legs with the clips copied along, so the errors of ci1193b-f came from the missing clips, as noted.

- Live slot ci1193h (2026-12-27 23:10 UTC, linuxlt, the same bundle and the same two legs, both gates passed), the camera list asked again:
  - The page asked at once, after 5 s and after 10 s: 0 video inputs each time in both legs, getUserMedia NotFoundError at once and at 5 s, no devicechange event. It isn't that the page asked too early.
  - Why, from the run's log and the sources: our fixture camera can't be listed anywhere. WebRTC (modules/video_capture/linux/pipewire_session.cc, the version in Chromium 140) keeps a camera only if it read a format with one fixed pixel format and one fixed size. The log has "Found Camera" and no "Found Format", and the engine's capture service then reported 0 devices. PipeWire's videotestsrc, the fixture, offers a choice of three pixel formats and a range of sizes (spa/plugins/videotestsrc/videotestsrc.c).
  - So (b) of ci1193f and the 0 video inputs of ci1193g and ci1193h say nothing about a real camera, which normally offers fixed sizes. Shown so far: the portal answers, and the engine gets the PipeWire remote and finds the node.
  - H.264 plays in both legs (92 frames decoded, 0 dropped). The box reads the same as before the run.
  - Next step: the same two legs with a fixture that offers one fixed format (GStreamer's pipewiresink in provide mode, YUY2 640x480 at 30/s), with a gate that reads the node's formats before the page asks. Listed then: the web engine's camera works in the 6.12 Flatpak once WebRtcPipeWireCamera is on, and the open question is whether OST turns it on. Not listed: the fault is in Qt's build or Chromium, to be reported there with that log.

- Live slot at1193 (2026-12-28 00:50 UTC, linuxlt, KDE Plasma, the same trial bundle in its own installation, OST without an account, AT-SPI read only, nothing pressed): the 6.12 Flatpak reaches the desktop's accessibility bus, and OST's windows and controls can be read there.
  - The sandbox has the session's accessibility bus (AT_SPI_BUS_ADDRESS at Flatpak's own socket). After 20 s OST was one application on it with three windows: "Chat | OST" (370 objects, 303 with a name, its buttons listed by name), "Cast" (19 objects, 15 named) and "OST notifications" (empty, since there was none).
  - No screen reader was on in the session (IsEnabled and ScreenReaderEnabled were false), and the runner started OST with QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1; the Flatpak doesn't set that. By Qt's source it isn't needed there: with AT_SPI_BUS_ADDRESS set, as Flatpak does, Qt turns its accessibility on without asking anything else (qtbase 6.11, src/gui/accessible/linux/dbusconnection.cpp; 6.12's file not read). A run without the switch is still to be done.
  - Not measured: a start without that switch, reading with Orca itself, pressing a control over AT-SPI, a signed-in window, and the web engine's pages (OST showed none).
  - The PC reads the same as before the run: installations, OST's permissions and both data folders.
<!-- SECTION:NOTES:END -->
