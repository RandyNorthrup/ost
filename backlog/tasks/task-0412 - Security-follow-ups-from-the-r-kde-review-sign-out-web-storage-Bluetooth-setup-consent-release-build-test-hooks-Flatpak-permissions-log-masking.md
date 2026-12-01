---
id: TASK-0412
title: >-
  Security follow-ups from the r/kde review: sign-out web storage, Bluetooth
  setup consent, release-build test hooks, Flatpak permissions, log masking
status: In Progress
assignee:
  - '@t410'
created_date: '2026-12-01T06:48:00Z'
updated_date: '2026-12-01T08:46:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A public static review of v0.2.1 (HEAD c6ff289) posted on r/kde raised five points. The v0.3.0 and v0.4.0 release notes do not answer them directly, although TASK-0313, TASK-0314, TASK-0315 and TASK-0317 worked on the same areas. Each point is checked again against current main and recorded as real (fixed here) or not real (with the evidence):

1. Web cookies and storage persist after sign-out.
2. The optional Bluetooth calling setup changes system D-Bus policy and can disable ModemManager.
3. A calendar test hook runs JavaScript supplied through local launch flags.
4. The Flatpak asks for network, Downloads and Secret Service.
5. Log masking is pattern-based.

Built so far (before this task): TASK-0313 per-profile web storage and a wipe on the restart after sign-out; TASK-0317 install-hfp-calls.sh lists changes, asks first, asks separately for ModemManager and --uninstall restores; TASK-0315 test-harness cargo feature with release builds refusing harness flags; TASK-0317 Flatpak --device=dri and justified finish-args; TASK-0314 scrub_secrets on every log event and PII masking on export.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Point 1 (sign-out web storage): result recorded with evidence; signing out or removing an account leaves none of that account's QtWebEngine cookies, local storage, IndexedDB, cache or service workers in any web profile OST uses, other accounts' storage is untouched, a test covers it, and a live sign-out of ost-test1 on linuxlt leaves the profile's storage folder gone or empty
- [ ] #2 Point 2 (Bluetooth calling setup): result recorded with evidence; nothing applies the D-Bus policy or ModemManager change silently (no package install script, no app start), the user sees every change and opts in explicitly, it can be undone with documented steps and a script, and SECURITY.md and PRIVACY.md describe it
- [ ] #3 Point 3 (test hooks): result recorded with evidence; every hook that runs caller-supplied JavaScript or exists only for harnesses is compiled out of or refused by release builds, CI and agent builds (agent-build.yml, wslbuild.sh, ghbuild.sh) keep the harness, and the release artifact is checked to have the hooks off
- [ ] #4 Point 4 (Flatpak permissions): result recorded with evidence; network, Downloads and Secret Service are each narrowed where possible without breaking sign-in, token storage or downloads, every remaining permission has a reason in the manifest, and the Flatpak is built and tested with a sign-in and a file download
- [ ] #5 Point 5 (log masking): result recorded with evidence; logs and exports mask e-mail addresses and UPNs, display names where logged, phone numbers, meeting join passcodes, file sharing tokens (?e=, tempauth, sig=, SAS), Authorization headers, refresh/ID/Skype tokens and client secrets in JSON bodies, and message bodies, using structured redaction of known secret fields as well as patterns, with unit tests
- [ ] #6 SECURITY.md, PRIVACY.md and docs updated; CHANGELOG entry under Unreleased
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check each point against main @ 16bf1043 and record evidence in the notes.
2. Point 1: wipe the first account's web storage right after Qt quits when it signs out while other accounts stay (today it waits for its next start); unit tests for exact per-profile folders; live sign-out of ost-test1 in a throwaway profile on linuxlt.
3. Point 2: check packages and the app never run the HFP setup; fix the contrib README's outdated --yes wording; manual undo steps in SECURITY.md and PRIVACY.md; dry run on linuxlt.
4. Point 3: move the hooks that evaluate caller-supplied JavaScript into HarnessScript.qml and leave it and the QtTest-based *Test.qml files out of non-harness builds (build.rs); remove the unused LoopPage.evalForTest; gate the engine's traffic-dump variables behind a dev-hooks feature that test-harness turns on; CI release job checks the built QML module; check the v0.4.0 release binary refuses the flags.
5. Point 4: tokens in the Flatpak through the Secret portal (per-app secret, encrypted file) so --talk-name=org.freedesktop.secrets goes; network and xdg-download kept with reasons; build the Flatpak on linuxlt and test sign-in, a restart that keeps the sign-in, and a download.
6. Point 5: structured redaction of secret and personal JSON fields in every log line; more URL patterns (passcodes, sharing links, authkey, camelCase token keys, header forms); the log file also masks e-mail addresses, phone numbers and message text and is created 0600; tests.
7. Docs (SECURITY.md, PRIVACY.md, docs/desktop.md, flatpak manifest comments), CHANGELOG Unreleased; PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence on main @ 16bf1043 (before this task):
- Point 1 (sign-out web storage): mostly NOT REAL since 0.3.0 (TASK-0313). Every WebEngineView takes Main.qml's webAppsProfile (storage name ost-apps / ost-apps-<OST_PROFILE>, backend.rs web_storage_name); VideoFilterHost uses Qt's default off-the-record profile (nothing on disk). Signing out of the only account writes wipe-web-storage and restarts; main.rs removes ~/.local/share/OST/QtWebEngine/<name> and ~/.cache/OST/QtWebEngine/<name> before Qt WebEngine starts. An added account that signs out is removed with its profile after quit (remove_profile_if_requested). Gap (REAL, small): signing out of the first account while other accounts stay signed in only wrote the marker and quit, so its cookies/storage stayed on disk until that profile's next start.
- Point 2 (Bluetooth setup): change itself is REAL by design (D-Bus policy lets your user own org.freedesktop.ModemManager1; ModemManager can be stopped), but consent and undo were already there since 0.3.0 (TASK-0317): install-hfp-calls.sh lists every change, --dry-run, asks, separate ModemManager question (--yes never implies it), --uninstall restores files and ModemManager state. No package runs it: debian/ has no maintainer scripts, the rpm spec has no %post, the PKGBUILDs have no install=, Flatpak/AppImage/tarball only ship or mention it; the app only names it in a log reason (hfp_calls.rs). Gaps: contrib/pipewire/README.md still said --yes skips the ModemManager question; no by-hand undo steps; SECURITY.md only linked PRIVACY.md.
- Point 3 (test hooks): NOT REAL for release builds since 0.3.0 (TASK-0315): without the test-harness feature main.rs refuses every harness flag before Qt starts (exit 2). Checked the v0.4.0 release .deb on linuxlt (SHA256SUMS OK): --nav-test, --cal-test --cal-page-steps=cv.x(), --loop-test --loop-steps=/tmp/x, /tmp/shot.png, --sign-out-test all exit 2 "unrecognized option". Residual: the QML that evaluates harness script (Main.qml cal-page-steps Function(), loopJs, LoopPage.evalForTest, unused) and the QtTest checks were still compiled into release builds behind backend.testHarness(); the engine's OST_TROUTER_DUMP_DIR / OST_DUMP_RTP / OST_DUMP_MIC / OST_PICKER_DEBUG / TEAMS_EPCONV_URL worked in release builds.
- Point 4 (Flatpak): network and xdg-download (already the narrowest folder form) needed; --talk-name=org.freedesktop.secrets REAL and avoidable: the Secret portal exists on KDE (kwallet ksecretd, linuxlt) and GNOME (gnome-keyring).
- Point 5 (log masking): partly REAL. scrub_secrets (every log writer) was regex only: missed camelCase JSON keys (refreshToken, idToken, clientSecret, accessToken), JSON inside strings, header-map Debug output, meeting passcodes (?p=), sharing links (/:w:/ paths, 1drv.ms, ?e=, ?share=), authkey; the log file kept e-mail addresses, phone numbers, names and message bodies (only exports masked them; info-level lines such as signaling.rs "Call accepted (...): {body}" log reply bodies with participants' display names); the log file was created with the umask's mode (0664 on linuxlt, folder 0700).

Live, linuxlt, 2026-12-01 (harness build of this branch, own XDG_CONFIG/DATA/CACHE/STATE folders under ~/ost-build-t410/xdg, OST_NO_KEYRING=1 so no keyring entry; signed in with ost-signin over CDP port 9885/9886):
- A, only account: ost-test1 signed in -> xdg/data/OST/QtWebEngine/ost-apps held Cookies (16 cookies on login.microsoftonline.com, .microsoftonline.com, login.live.com), Local Storage, Session Storage, GPUCache; 1.8 MB data + 788 KB cache. --sign-out-test: "signed out: removed web storage .../data/OST/QtWebEngine/ost-apps" and ".../cache/OST/QtWebEngine/ost-apps" at the restart; the restarted sign-in page's new ost-apps has 0 cookies (no ESTSAUTH*), config.toml no token fields, accounts.json empty.
- B, first account signs out while another stays (the gap fixed here): default = ost-test1, OST_PROFILE=t410b = ost-test3, each with 16 cookies. Default --sign-out-test: "signed out of this account; the others stay signed in", window quit, 1.7 s later "removed web storage" for data and cache ost-apps; ost-apps-t410b untouched (16 cookies), t410b still running and in accounts.json. Then t410b signed out: its ost-apps-t410b data and cache removed at its restart. QtWebEngine folders empty at the end.
- Log files created 0600 (xdg/state/ost/*.log); no e-mail address, tenant name or eyJ in them.
- Found while checking: QML console output went to stderr through Qt's default handler, not the redaction, and the calendar harness's Connections printed calendar replies (free/busy with people's addresses) in every run ("qml: CALTEST action availability ok {\"freeBusy\":{\"<address>\":...}}" in a --sign-out-test run). Fixed: Qt message handler (native.cpp) -> ost_qt_message -> redact; that Connections only with --cal-test; stderr masks people too in release builds whose stderr isn't a terminal (desktop launches: journal).

Flatpak, linuxlt, 2026-12-01. The bundle came from the release workflow's dry run on this branch (run 46603048105, OST-0.4.0-dryrun16-x86_64.flatpak at 9daad72c). release.yml's flatpak job built it without the test-harness feature. Installed with --user.
- flatpak info --show-permissions: no org.freedesktop.secrets. Session bus: Notifications, StatusNotifierWatcher, Unity, KWin, plus the KDE runtime's own names. Filesystems: xdg-download, xdg-run/pipewire-0, kdeglobals:ro. Devices: dri.
- Sign-in as ost-test3 (ost-signin over CDP): the log says "the sign-in is sealed with the desktop's Secret portal" (KWallet's ksecretd on Plasma). ~/.var/app/.../config/teams-cli/tokens.sealed is 0600 (v/iv/ct/mac, no token text). config.toml has tokens_in_keyring = true and no token fields. The host's Secret Service has no item whose account ends in the app id.
- Restart (flatpak kill, then run): the tokens came from the sealed file (stored sign-in, silent renewal, Trouter connected). No sign-in page appeared.
- Download: OneDrive > 0.2.0 release checklist > Download wrote ~/Downloads/0.2.0 release checklist.loop (26 KB) from inside the sandbox, and OST showed "1 file was downloaded". The file was deleted afterwards.
- Sign out (profile menu): the restart removed the web storage, both data and cache ost-apps. tokens.sealed now holds the empty sign-in.
- Log file: no e-mail address, no eyJ.
- Incident: right after the download, a click landed on the file row (the release of my context-menu click), and OST opened the Loop file's web address through the OpenURI portal. Randy's Chrome on linuxlt opened a login.microsoftonline.com page. Nothing was entered and no camera or mic was involved. I closed that window within about 15 s. BROWSER=/bin/true doesn't reach a Flatpak, because its links go through the portal.
- Cleanup: the app was uninstalled with --user --delete-data, and ~/.var/app/io.github.RandyNorthrup.ost is gone. Still there: the per-app secret that the Secret portal keeps in KWallet for the app id (removing it needs the wallet's access prompt). An "Unlock Login Keyring" prompt is open on linuxlt (gcr-prompter started at 00:40:58, before my Flatpak run). It isn't mine, so I left it alone.
<!-- SECTION:NOTES:END -->
