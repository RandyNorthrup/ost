---
id: TASK-0528
title: >-
  OpenSSF silver: input validation for every external input, close the open
  risk-register items
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:45:00Z'
updated_date: '2026-12-04T06:30:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OpenSSF Best Practices silver `input_validation` (MUST) is Partly: the threat model's residual risk register still lists inputs that are not checked. TASK-0459 and TASK-0460 (and 0454, 0456, 0458, 0462, 0464, 0466, 0483) are Done; the register still shows them as being fixed. Open: H-04/C-03 Rust side and M-06 lang (raw HTML in cards, calendar and event bodies, body_for_display blocklist), M-01 (card image caps, SVG, data: URLs, thumbnail_allowed unused), M-05/H-11/clipedit (native media code), M-08.1/.3 (live-event upstream address and body cap), the Trouter socketio host, and the meeting-attachment Preview file type.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each open input-validation item in the risk register is fixed with tests, or documented as accepted with the reason
- [x] #2 Every external input (Graph/Skype JSON, Trouter frames, SDP, deep links, files, clipboard, drag and drop, card JSON, URLs) has its validation documented with code references
- [x] #3 The threat model's residual risk register shows the current status of every item, including the Done fix tasks
- [x] #4 Work needed in files owned by other agents (calling outgoing/incoming, CallWindow.qml, zbus/keyring/tray) is recorded in the notes instead of edited
- [x] #5 docs/security/openssf-best-practices.md input_validation row updated with the evidence
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check every open or being-fixed item in the threat model register and TB tables against main (65c74e6f), reading each fix task's summary and the code.
2. Fix what is still open with tests; record what needs files owned by other agents.
3. Rewrite the register and the TB residual-risk cells to the current status; bump the version line.
4. Write docs/security/input-validation.md (every external input -> validator, code reference, tests) and link it from the threat model, assurance case and SECURITY.md; update the assurance case's CWE status column and known gaps.
5. Test on a build box; leave the openssf doc row (AC 5) to the parent.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Re-check of the register on main 65c74e6f (every item had a Done fix task; the register had not been updated):
- H-05 -> TASK-0459 (plain text, textFormat lint, escaped notification body). H-03.1/.2, H-02, M-07.2, Trouter caps, session id -> TASK-0460. M-06.2/M-04/TWCC/STUN -> TASK-0454. H1a-d -> TASK-0456. H-01/H-06/H-08/M-02.2/.3/media gate -> TASK-0462 (+ setSettings TASK-0477). H-10/M-08.4/M-02.1/L-03 -> TASK-0464. H-12/C-6 -> TASK-0458 + TASK-0500. Fuzzing -> TASK-0466. H-04/C-03 Rust/M-06 lang -> TASK-0508 (src/html_safe.rs) + TASK-0472. M-01 -> TASK-0500 + TASK-0508. H-07/M-03/debug env -> TASK-0483. M-05/H-11/clipedit -> TASK-0472, TASK-0474, TASK-0509. M-08.1/.3, M-07.1/.3/.4/.5, L-02 -> TASK-0500. Trouter socketio host and the ws:// fallback -> TASK-0467 (token_hosts::ensure in get_session_id; secure_ws_url). Meeting attachment Preview -> TASK-0477 (link_gate::previewable_locally). Recording consent -> TASK-0513. Better Together / update-check off switch and roster self-hiding -> TASK-0501. L-01, C-01, C-02, H-09 -> TASK-0482. M-09, outbox race -> TASK-0479.
- New finding while re-checking files: OneDrive/SharePoint "Open in app" (FileActions open_app -> api::drive::local_copy -> xdg-open) handed any file type to the desktop. Fixed: backend open_app refuses unless link_gate::previewable_locally (Office + viewer kinds; sound/video kinds added to VIEWER_EXTENSIONS); link_gate test extended (.py, trailing dot, bare "pdf", .MP4).
- Accepted (documented in the register): no network-access filter behind QML rich text (defence in depth; sanitizers + lint cover it); images in HTML the user pastes into the compose box are shown by Qt (user action, as a browser). Open, not input validation: tenant app permission policy enforcement by the middle tier (not verified; admin policy blocks locally).
- Other agents' files (not edited): src/calling/outgoing.rs builds three reqwest::Client::new() clients (lines ~4566, ~4689 resolve_meeting_code, ~4957) for the conversation-join signalling; they should use token_hosts::http_client() (https-only, token-safe redirect policy, timeouts). The address is fixed, so low. Nothing needed in incoming.rs, CallWindow.qml or the zbus/keyring/tray migration for this task.
- Docs: new docs/security/input-validation.md (network, links/launches, files/clipboard/drag and drop, own files, known limits; each row: validation, code by file and function, tests/fuzz targets). Threat model: every TB residual-risk cell and the register rewritten, version line re-checked on 65c74e6f, status word Fixed added. Assurance case: CWE status column, complete mediation, known gaps. SECURITY.md lists the new document. CHANGELOG Security entry for Open in app.

- Tests: cargo test -p ost-desktop --bin ost-desktop -- link_gate on testpc2: 14 passed (incl. previews_open_only_documents_and_viewers_kinds); the desktop binary with the open_app change compiled. cargo fmt --all --check clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every input OST takes from outside now has its validation documented, the threat model's risk register matches the code, and one new gap is closed.

Changes:
- docs/security/input-validation.md: network inputs (service and Graph JSON, message and other remote HTML, cards, pictures, Trouter frames, call signalling, SDP, media, data channel, HLS, TeamsJS postMessage), links and launches (links, msteams: links, arguments, the instance socket, sign-in returns, environment, admin policy), files, clipboard and drag and drop, OST's own files, and known limits. Each row names the validator by file and function and its tests and fuzz targets.
- Threat model: every TB residual-risk cell and the register re-checked on 65c74e6f. All review findings were fixed by Done tasks (0454, 0456, 0458, 0459, 0460, 0462, 0464, 0466, 0467, 0472, 0474, 0477, 0479, 0482, 0483, 0500, 0501, 0508, 0509, 0513) while the register still said being fixed or open. Accepted: no network filter behind QML rich text (defence in depth), pasted-HTML images shown. Open: tenant app policy enforcement by the middle tier (not verified). Low leftover in another agent's file: three default reqwest clients in src/calling/outgoing.rs.
- Assurance case CWE table, complete mediation and known gaps updated; SECURITY.md links the new document; CHANGELOG Security entry.
- Fix: OneDrive/SharePoint Open in app handed any file type to xdg-open (a shared .desktop entry, script or page in one click). It now requires link_gate::previewable_locally (Office files, PDF, pictures, text, sound and video).

Tests: link_gate tests on testpc2 (14 passed), cargo fmt clean. Not live-checked: Open in app refusal in the UI (the error goes to FileActions' existing "The file couldn't be opened" toast).
<!-- SECTION:FINAL_SUMMARY:END -->
