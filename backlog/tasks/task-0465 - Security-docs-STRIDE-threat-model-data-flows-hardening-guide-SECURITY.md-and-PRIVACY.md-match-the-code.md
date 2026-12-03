---
id: TASK-0465
title: >-
  Security docs: STRIDE threat model, data flows, hardening guide; SECURITY.md
  and PRIVACY.md match the code
status: Done
assignee:
  - '@claude-q24'
created_date: '2026-12-03T02:20:00Z'
updated_date: '2026-12-03T03:52:00Z'
labels:
  - security
  - docs
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST needs enterprise-grade security documentation built from the actual code: a STRIDE threat model per trust boundary (Microsoft services, other Teams users, embedded web apps/NAA, meeting participants, local IPC, local files, Flatpak vs native, supply chain), a personal-data flow inventory, and a deployment hardening guide for organizations. SECURITY.md and PRIVACY.md must agree with the code. Docs only (Q24 of the review fixes); real bugs found are reported, not fixed here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/security/threat-model.md covers every listed trust boundary with assets, STRIDE threats, mitigations cited by file:line and honest residual risks, marking items under an open fix task as being fixed
- [x] #2 docs/security/data-flows.md lists the personal data OST stores (where, permissions, retention) and sends (to whom), checked against the code
- [x] #3 docs/security/hardening.md gives organizations recommended settings by their real names: package choice, log level, extended diagnostics, Better Together and room remote, web apps, Copilot, auto-update
- [x] #4 SECURITY.md lists 0.4.2 as supported, the reporting process and attestation verification, and links the new docs
- [x] #5 PRIVACY.md statements the code contradicts are corrected and each contradiction is listed in the task notes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Gather facts per trust boundary from the code (six parallel read-only surveys), spot-check the load-bearing citations by hand.
2. Map the verified review findings to the open fix tasks (0454, 0456, 0458, 0459, 0460, 0462, 0464, 0466) and mark the rest open.
3. Write docs/security/threat-model.md, data-flows.md, hardening.md.
4. Correct SECURITY.md and PRIVACY.md where the code contradicts them; link the new docs from SECURITY.md and README.
5. Script-check every path:line citation (file exists, lines in range) and every relative link/anchor.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Docs only; no code changed. Line numbers cited as of 6a611f67 (0.4.2); the review snapshot 7b54ab60 differs only in metadata files, so its line numbers still hold.

All 321 path:line citations in docs/security/*.md were script-checked (file exists, every line within the file); relative links and anchors in the six touched Markdown files resolve.

Contradictions found and corrected:
SECURITY.md
- "redirects off those services aren't followed" / "Card and preview pictures ... never over plain HTTP": recorder commandUrl (H-03.1), call-controller links (H-03.2), Trouter session request and ad-hoc reqwest clients don't follow the rule; QML rich text loads http(s) images named in message text (H-05).
- "signing out clears it" (web storage): only the desktop sign-out; teams-cli logout doesn't write the wipe marker (src/auth/oauth.rs:766-774).
- "No test hooks in releases": QTWEBENGINE_REMOTE_DEBUGGING and QTWEBENGINE_CHROMIUM_FLAGS still work in release builds.
- "Logs never hold credentials": Trouter session id at INFO (src/trouter/session.rs:203, websocket.rs:27).
- Flatpak "no devices other than the GPU": sound too (pipewire-0, PulseAudio).
- AUR ost-bin checksum is computed from the script's own download, not cross-checked with the attested SHA256SUMS (update-aur.sh:39).
- Supported versions: now a table with 0.4.2; reporting process expanded; attestation section covers SHA256SUMS, offline bundles, and states packages are not GPG-signed.
PRIVACY.md
- Host list missed *.trouter.io, urlp.sfbassets.com (src/auth/token_hosts.rs:30-44) and augloop.office.com (Write with Copilot).
- "The few things it fetches from outside Microsoft are listed below": card pictures load from any https host the sender names (src/api/emoticons.rs:396-464); H-05 remote loads; third-party Teams apps load their publisher's site and get UPN/oid/tid.
- "OST sends a token only ... to the Microsoft service it is for": same exceptions as above.
- Sign-out "leaves the caches, the drafts and the log": also outbox, chat-requests, downloads.json, hub.json, topn-people.json, support/feedback folders, /tmp files; teams-cli logout keeps the web profile.
- "Everything is in your home folder, and readable only by you": outbox.json, chat-requests.json, downloads.json, topn-people.json, calling-endpoint-id, ddv.json use the umask mode; ~/.local/state/ost is 0700 only after the first drafts save; /tmp/ost-branding-*.jpg and /tmp/ost-graphics are outside home.
- Store table missed chat-requests.json, topn-people.json, tokens.sealed, card pictures, open/ and attachments/ copies, the Desktop support folder, the self-written launcher entry.
- Extended diagnostics "up to 64 MB": 64 MB plus one .previous.log (about 128 MB).
- Flatpak BlueZ "nothing is paired or changed": room mode also advertises a beacon (desktop/src/room_ble.rs:346-371).

New findings while documenting (not in the review tables; for routing):
- src/trouter/session.rs:169-185: X-Skypetoken sent to the socketio host from the negotiate reply with no token_hosts check, plain reqwest client; src/trouter/websocket.rs:23-25 maps http:// to unencrypted ws://. Low (reply comes from Microsoft over TLS).
- QTWEBENGINE_REMOTE_DEBUGGING honoured in release builds (OST never clears it; desktop/src/main.rs:356-370 keeps QTWEBENGINE_CHROMIUM_FLAGS). Env control gives a localhost DevTools port onto the signed-in web profile, reachable by other local users. Low.
- Meeting-invite attachment Preview saves under the organizer's name and xdg-opens it with no file-type check (desktop/src/backend.rs:34200-34212, desktop/qml/MeetingForm.qml:4439). Low.
- M-09 is wider than the table: also downloads.json (src/api/downloads.rs:31-48), chat-requests.json (desktop/src/backend.rs:8263-8277), topn-people.json (src/api/search.rs:1362-1367,1431-1438), calling-endpoint-id (src/trouter/registrar.rs:80-96); ~/.local/state/ost created with umask by the log (desktop/src/main.rs:299). H-09 also covers $TMPDIR/ost-graphics (src/api/event_form.rs:1108-1126) and the ost-hid-control $TMPDIR fallback (src/calling/hid_telephony.rs:1085-1090).
- No explicit recording-consent prompt (grep finds none in calling); needs Teams research.
- No off switch for Better Together (desktop/src/backend.rs:13462) or the update check (desktop/qml/Main.qml:2851-2856); feature gaps for managed deployments.
- A participant's own endpointMetadata can mark it hidden in the roster (src/calling/roster.rs:133-147); unverified whether the service passes it through.

Review batches with no fix task at the time of writing (marked Open in the register): 2 (Rust sanitizer: H-04, C-03 Rust side), 4 (rest of H-12, M-01, M-08.1/.3, M-07.1/.3-.5, L-02), 7 (H-07, M-03), 8 (C-01, C-02, H-09, M-09, L-01), and M-05/H-11 from batch 5. Update the register when those tasks exist.

- Codex P2 (PR #166): Optional connected experiences only empties the GIF picker; GIFs in received messages still load from Giphy (desktop/qml/Conversation.qml:3588-3593). data-flows.md, hardening.md and PRIVACY.md now say so, and the hardening guide says to block media*.giphy.com at a proxy if needed.

- Codex round 2 (PR #166), all verified in the code and fixed:
  - The Extended diagnostics log is size-checked only at start (desktop/src/main.rs:309-316); in a session it grows without a limit. The earlier "about 128 MB" was wrong; data-flows, hardening and PRIVACY now say startup-only rotation. New finding for routing: no in-session size cap on the log (disk use on long-running sessions), low.
  - "Removing everything" now covers every keyring entry (teams-tokens:<profile> per added account, Flatpak @ suffix; src/config/mod.rs:132-144) via `secret-tool clear service ost`, plus the Secret-portal secret; PRIVACY likewise.
  - pushToRoomAudio only drives automatic USB room-device selection (desktop/src/backend.rs:34790-34795); nearby-room discovery and picking stay available (desktop/qml/PreJoin.qml:80-106). The hardening guide no longer presents it as a room-access control.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Security documentation for organizations, built from the code at 0.4.2 (docs only).

Added:
- docs/security/threat-model.md: STRIDE per trust boundary (Microsoft services/TLS, other Teams users, embedded web apps/NAA, meeting participants, local IPC, local files, Flatpak vs native, supply chain) with assets, mitigations cited by path:line, residual risks, and a register mapping every verified review finding to its fix task (0454/0456/0458/0459/0460/0462/0464/0466) or Open.
- docs/security/data-flows.md: every personal-data file OST writes (path, mode, when, retention, what sign-out removes) and every destination it sends to.
- docs/security/hardening.md: package choice (Flatpak, optional KWin/BlueZ overrides), updates (notify-only, no off switch), sign-in storage, logging (fixed info file log, RUST_LOG, Extended diagnostics), rooms and Better Together, web apps, Copilot, environment variables, Entra ID/Conditional Access notes (OST signs in with Teams' first-party client IDs), a checklist.

Changed:
- SECURITY.md: supported-versions table with 0.4.2; reporting process (triage, private fix, advisory/CVE, disclosure); SHA256SUMS and offline attestation verification; links to the new docs; no-certification statement; corrected claims the code contradicts.
- PRIVACY.md: corrected host list, outside-Microsoft fetches, token exceptions, file modes, stored files, sign-out leftovers, log size, BlueZ in room mode.
- README.md: links to the three new docs.

Checks: all 321 citations script-checked against the files (exists, lines in range); relative links and anchors resolve. Contradictions and new findings are listed in the notes.

Follow-ups: the new findings in the notes need routing; the register's Open rows need fix tasks; SECURITY.md gives no response-time commitment (a maintainer decision).
<!-- SECTION:FINAL_SUMMARY:END -->
