---
id: TASK-0501
title: >-
  Enterprise admin policy: /etc/ost/policy.json locks settings and turns
  features off
status: Done
assignee:
  - '@claude-q27'
created_date: '2026-12-03T12:38:00Z'
updated_date: '2026-12-03T17:45:00Z'
labels:
  - security
  - enterprise
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST has no admin policy (docs/security/hardening.md, #166): every setting is per user and some features (update check, Better Together, room proximity) have no off switch. Add a system-wide, read-only policy file that admins control, which locks settings (shown as "Managed by your organization" with a lock, as Teams shows policy-managed settings) and turns features off so they make no network calls and run no background tasks. Also research recording-consent prompt parity with Teams and whether a participant can hide themselves from the roster through their own metadata (src/calling/roster.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Policy is read from /etc/ost/policy.json (native) and from the same path exposed read-only to the Flatpak; versioned JSON schema; unknown keys are ignored with a warning; a malformed file fails closed to 'no policy' with a warning
- [x] #2 Policy covers: update check, Better Together/phone pairing, room remote and Teams Rooms proximity, web apps allow/deny by app id, Copilot/AI, optional connected experiences, log level ceiling and Extended diagnostics, link handling, download folder, feedback/diagnostic data submission, auto-start, allowed account types and tenant IDs
- [x] #3 Policy wins over user settings at read time, and update_settings rejects writes to a locked key
- [x] #4 Settings shows a locked setting with a lock icon and 'Managed by your organization', control disabled
- [x] #5 A feature turned off by policy makes no network call and runs no background task (update check, Better Together, room proximity)
- [x] #6 A sign-in of a disallowed account type or tenant is refused and its tokens dropped
- [x] #7 ost-desktop --print-policy prints the effective policy for admins
- [x] #8 hardening.md documents the policy with the schema and an example policy.json
- [x] #9 Research notes: recording-consent prompt parity, and roster self-hiding via metadata (fixed if Teams doesn't allow it)
- [x] #10 Tests: parsing, precedence, write rejection, disabled feature makes no network call, tenant restriction; live check on linuxlt with a test policy file
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. teams_cli::policy: read /etc/ost/policy.json (Flatpak: /app/etc/ost via an unmanaged extension, else /run/host/etc/ost), versioned schema, warnings for unknown/wrong keys.
2. Map policy keys to desktop.json keys and account settings; overlay at read time (with_settings), refuse writes in update_settings and change_setting.
3. Gate features at their entry points (update check, Better Together registration, room BLE/remote, Copilot/AI, Giphy and link previews, feedback/DDV/CQF, apps in app bar, tabs, app host, add app/tab, cameras/mics by name, sign-in by account type and tenant, auto-start at start, log ceiling).
4. Settings UI: Managed row (lock + "Managed by your organization"), controls disabled.
5. --print-policy; hardening.md section with schema and example; Flatpak manifest extension point.
6. Research: recording consent parity, roster self-hiding (fix: only bots may hide).
7. Tests + live check on linuxlt with OST_POLICY_FILE (test-harness builds only).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built on origin/main 2dc59b7f. Nothing of this existed before (rg for policy.json, "managed by your organization", print-policy: none).

## Flatpak
- Checked on linuxlt (Flatpak 1.16.6): `flatpak run --filesystem=/etc/ost-flatpaktest:ro ...` prints `Not sharing "/etc/..." with sandbox: Path "/etc" is reserved by Flatpak`, so `--filesystem=/etc/ost:ro` can't work.
- Chosen: Flatpak's own mechanism, an unmanaged extension point (`add-extensions: io.github.RandyNorthrup.ost.Policy`, directory etc/ost, version 1, no-autodownload), the way Firefox's (org.mozilla.firefox.systemconfig) and Chromium's Flatpaks take policies. Admins put the file at /var/lib/flatpak/extension/io.github.RandyNorthrup.ost.Policy/x86_64/1/policy.json; it shows read-only at /app/etc/ost/policy.json. Fallback: /run/host/etc/ost/policy.json with `--filesystem=host-etc:ro` (documented as broader).
- Not live-tested in a Flatpak build (none built in this task); the reading code is the same as native, only the path differs.

## How Teams shows policy-managed settings (Teams 26304 bundles on linuxlt, ~/teams-26304)
- Settings app: an admin-managed setting keeps its card, its toggle is disabled (allowToggle false) and grey sub-text says so (`location_settings_managed_by_admin`; string "This setting is managed by your administrator.").
- Meeting options: locked options carry a lock (OST's MeetingOptionsDialog already copies it: lock-closed-16, "This option is locked by admin.") and "Some settings are managed by your organization." / "This content is managed by your organization.".
- OST now: a Managed row (lock-closed-16 + "Managed by your organization", 12 px secondary text; accessible name "This setting is managed by your organization.") under the disabled control.
- No visual check on testpc1's Teams: ost-test1 has no admin-managed setting in Settings to look at, so the bundle code was the reference.

## Research: recording-consent prompt parity
- Teams: everyone gets the recording notice when recording or transcription starts (with the tenant's privacy link). With the meeting policy `ExplicitRecordingConsent` ("Require participant agreement for recording and transcription"), participants are muted with camera and share off until they agree (Yes / No; No leaves them view-only); the starter is auto-consented (docs/parity/meetings.md:111,602; docs/parity/calls.md:414).
- OST: shows the recording indicator in the call header (CallWindow.qml recordingState, who started it in its tooltip) and Teams' "will begin when the meeting starts" notice, but **no explicit consent prompt** and no "recording has started" notice; ExplicitRecordingConsent isn't read.
- Gap, not fixed here (research only). Needs a follow-up task: the recording notice, and the consent gate that keeps mic, camera and share off until Yes. Not filed: ids 0502/0503 are being created in other worktrees right now, so the coordinator should file it.

## Research: roster self-hiding (src/calling/roster.rs is_hidden)
- OST hid anyone whose roster entry had `details.hidden`, any endpoint's `endpointMetadata.__platform.ui.hidden`, or `endpointMetadata.botData.hiddenParticipant`. Endpoint metadata (and a guest's details) come from the participant's own client, so a person could sit in a meeting unseen in OST.
- Teams 26304: its participant filter checks visibility only for bots when `enableParticipantVisibilityCheckOnlyForBots` is on (visible is read only when the id is a bot MRI), botData comes from bots' mcrData, and isInvisibleBot is used for bot callers. Whether Microsoft's service passes a person's `__platform` metadata through is unverified, so OST no longer relies on that.
- Fixed: only `28:` (application/bot) participants can be hidden by those flags; the call recorder and Teams' blacklisted bots stay hidden as before. Test: a_person_cant_hide_from_the_roster_with_their_own_metadata.

## Tests
- teams-cli (macbook build box): policy::tests (parsing, warnings, schema version, broken file, locked-settings mapping, apps, devices, accounts and tenants, log ceiling, --print-policy text), api::updates a_policy_that_turns_the_check_off_makes_no_network_call (a counting proxy sees no connection with the policy, one without), roster a_person_cant_hide_from_the_roster_with_their_own_metadata: 48 passed.
- ost-desktop: settings_cache_tests policy_locked_settings_win_and_cant_be_written (precedence and write rejection), policy_locked_account_settings_show_locked_and_refuse_changes, policy_refuses_personal_accounts_and_other_tenants, main release_builds_take_only_ost_and_qt_options (--print-policy).

## Live check, linuxlt, harness build with OST_POLICY_FILE (2026-12-03)
- Policy: updateCheck, betterTogether, teamsRooms, copilot, connectedExperiences, extendedDiagnostics, feedback off; fileOpenIn web, linkBrowser default, downloadFolder ~/Downloads/q27-managed, autoStart off, allowedCameras ["OST test camera"], personalAccounts false, an unknown key.
- `--print-policy`: names the file, schema 1, the policy and locked settings, and warns: writable by others, not owned by root, unknown key "somethingNew". Without the file: "No organization policy: no policy file at /etc/ost/policy.json".
- OST Test 3, `--settings-pages-test`: General's Auto-start, Privacy's call-quality survey, Extended diagnostics and Optional connected experiences, Devices' room mode and Manage devices, Files and links' download folder, ask-where-to-save, open-files-in and browser all disabled with the lock and "Managed by your organization"; About says "Updates are managed by your organization."; Copilot state all off (managed); the camera list empty (Integrated Camera not allowed, nothing opened). The log has no update-check request in 2+ minutes. Trouter registered TeamsCDLWebWorker, SkypeSpacesWeb and NextGenCalling; the Better Together transport rides in NextGenCalling's registration and isn't separately visible in the log, so that part rests on the code path (trouter ListenOptions gated by the policy).
- Personal sign-in: a throwaway profile (own XDG dirs, OST_NO_KEYRING, profile q27pers) signed in as OST Personal 2 through Microsoft's page (email code to ost-test2): log "browser sign-in complete" then "sign-in refused by the organization's policy"; nothing loaded (no "overview loaded"), no tokens left in its config, and the sign-in screen says "Your organization doesn't allow personal accounts in this app. Sign in with your work or school account." OST Personal 1's code couldn't be sent by Microsoft ("We couldn't send the code"), so Personal 2 was used. Throwaway folders removed afterwards.
- Fixed from the live check: the policy's download folder fell back to ~/Downloads when it didn't exist yet; it's made now. Managed rows under check boxes and radios line up with their labels.

Follow-up filed: TASK-0513 (recording notice and the ExplicitRecordingConsent consent prompt).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now has an enterprise admin policy. Administrators can lock settings and turn features off for every user of a machine. Before this, every setting was per user, and the update check, Better Together and Teams Rooms proximity had no off switch at all.

What changed:
- **Policy file:** `teams_cli::policy` (src/policy.rs) reads `/etc/ost/policy.json` once at start.
  - The Flatpak reads `/app/etc/ost/policy.json`, through the new unmanaged extension point `io.github.RandyNorthrup.ost.Policy`, because Flatpak reserves `/etc`. Its fallback is `/run/host/etc/ost/policy.json`.
  - The schema is versioned (1). Unknown and wrongly typed keys are ignored with a warning. Test builds only can point elsewhere with `OST_POLICY_FILE`.
- **Settings precedence:** policy values override desktop.json at read time (`with_settings`).
  - `update_settings` refuses changes to locked keys, and so do `set_setting` and `change_setting` (account settings: `controllerConnectedServicesEnabled`, the Copilot app switch).
- **Features off:** these don't run at all:
  - the update check (`api::updates::check`) and Better Together (not registered with Trouter);
  - Teams Rooms proximity, the room remote and room audio;
  - Copilot and AI features;
  - GIFs and GIF search from Giphy, and link previews;
  - feedback, call quality surveys and View Diagnostic Data.
- **Apps:** allow and block lists by app ID apply to the app bar, tabs, adding apps and tabs, the app host (core apps exempt), link unfurling and card bot invokes.
- **Devices:** cameras and microphones are restricted by name, in both listing and opening.
- **Other locked settings:** the log level ceiling, Extended diagnostics, where files and links open, the download folder (created when missing; no fallback to another folder) and auto-start (applied at each start).
- **Sign-in:** personal accounts and work accounts from tenants not on the list are signed out before anything loads, and the sign-in screen says why.
- **Settings UI:** a locked control is disabled, with a lock and "Managed by your organization" under it. This follows Teams 26304's settings app and its locked meeting options.
- **`ost-desktop --print-policy`** shows what's in force.
- **Docs:** hardening.md has an "Admin policy" section with the schema, an example (`docs/security/policy.example.json`), the Flatpak placement and the limits. The threat model and CHANGELOG are updated.
- **Roster:** only `28:` bots can now be hidden from People and the stage. Before, a person could hide by setting their own endpoint metadata.

Research is in the notes:
- **Recording consent:** OST has no explicit consent prompt and no "recording has started" notice, unlike Teams with `ExplicitRecordingConsent`. A follow-up task is needed.
- **Roster self-hiding:** fixed (see above).

Tests:
- The teams-cli policy tests and the update-check no-network test (a counting proxy).
- The roster self-hiding test.
- Desktop settings tests: precedence, write rejection, account locks, and the tenant and personal-account refusal.
- The `--print-policy` argument test.

Live check on linuxlt (harness build):
- Settings pages show the locked rows, and About says updates are managed.
- No update request was made; the camera list was empty.
- OST Personal 2's sign-in was refused.

Not verified:
- The Flatpak extension path in a real Flatpak build.
- Better Together's registrar transport on the wire; this relies on the code path.

PR #194.
<!-- SECTION:FINAL_SUMMARY:END -->
