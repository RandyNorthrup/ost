---
id: TASK-0536
title: >-
  Coverage: Trouter, TUI, config, auth helpers, video effects and engine
  utilities tests
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-05T05:05:00Z'
labels:
  - testing
dependencies:
  - TASK-0529
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/trouter, src/tui (with ratatui's test backend), src/config, src/auth (aad.rs, broker.rs, skype.rs, spa.rs), src/i18n.rs, src/policy.rs, src/net.rs, src/html_safe.rs, src/feedback.rs, src/private_files.rs and the other engine utilities, src/main.rs's argument handling, and vfx/src.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Trouter framing and registration, the TUI's screens and keys, config and policy are tested for behaviour and edge cases
- [x] #2 Each of these files reaches at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Split the area: TUI (ratatui TestBackend + synthetic keys), Trouter (framing, registrar via the HTTPS harness, websocket against a local server), vfx crate, and config/auth helpers/engine utilities/main.rs.
2. Tests in new *_tests.rs module files hooked with a two-line #[cfg(test)] #[path] mod per source file.
3. Build/test on the build boxes, measure with covcheck.sh, iterate until each file >= 80% or document why not.
4. One PR stacked on the harness PR; CI + Codex clean; DRY merge check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Line coverage per file, missed/total lines, before (2026-12-03 baseline) and after (PR #244, Coverage run 47480550148):
  - TUI: app 566/566 -> 53/566 (90.6%), sidebar 382/382 -> 4/382 (99.0%), search 261/315 -> 1/315 (99.7%), messages 185/779 -> 5/779 (99.4%), compose 166/210 -> 0/210 (100%), ui 127/127 -> 0/127 (100%), backend 95/119 -> 12/119 (89.9%), rich 57/342 -> 3/342 (99.1%), debug_log 45/122 -> 0/122 (100%), log_capture and help 100%.
  - Trouter: mod 522/1247 -> 170/1259 (86.5%), registrar 142/463 -> 12/471 (97.5%), session 127/127 -> 2/134 (98.5%), websocket 53/300 -> 16/311 (94.9%).
  - Config: mod 286/1308 -> 239/1372 (82.6%), portal_secret 69/243 -> 57/243 (76.5%).
  - Auth: aad 181/277 -> 2/278 (99.3%), broker 83/371 -> 5/371 (98.7%), skype 62/105 -> 0/105 (100%), mod 33/49 -> 0/52 (100%), spa 16/256 -> 2/256 (99.2%).
  - Utilities: i18n 94/410 -> 2/410 (99.5%), policy 68/474 -> 61/474 (87.1%), net 60/176 -> 3/176 (98.3%), html_safe 47/580 -> 11/580 (98.1%), feedback 33/382 -> 4/382 (99.0%), private_files 32/132 -> 14/132 (89.4%), redact 21/467 -> 20/467 (95.7%), private_fs 21/240 -> 8/240 (96.7%), svg 12/205 -> 1/205 (99.5%).
  - ost-vfx: voice_isolation 476/692 -> 121/692 (82.5%), lib 253/1032 -> 7/1033 (99.3%), sign_detection 130/530 -> 34/530 (93.6%), content_camera 124/1273 -> 5/1273 (99.6%), avatar 103/248 -> 1/250 (99.6%).
- Below 80%:
  - src/main.rs, 231/231 missed: teams-cli's argument parsing is tested (main_tests.rs, run by `--bins`), but cargo-llvm-cov's report doesn't count that bin's unit-test binary. The rest is main()'s dispatch to commands that need a live account, a microphone or a camera.
  - src/config/portal_secret.rs, 76.5%: the missed lines are app_secret() and retrieve(), the call to the desktop's Secret portal over D-Bus. A test would ask the build machine's real portal and keyring. The sealing, unsealing, file handling and retry timing are tested.
- Model-gated lines that CI can't reach: voice_isolation.rs about 835-851 and 909-1044, sign_detection.rs about 801-849. These are the existing tests that need the downloaded speaker and pose models (OST_VOICE_ISOLATION_MODEL, OST_SIGN_DETECTION_MODEL). Stand-in ONNX models built in the tests cover the surrounding code.
- Harness: MockServer::websocket_at and websockets_opened, additive. The Trouter tests use the harness's ws_route hook, so there is one WebSocket test seam. session::no_redirect_client goes through token_hosts::test_route. registrar::calling_id_path is None under cfg!(test), so tests don't write the profile.
- Codex P2: the TUI test no longer floods the process-wide event hub to provoke PushLagged, because the flood could evict other tests' events. That branch is left untested.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Coverage tests for the engine utilities, auth helpers, config, Trouter, the TUI, ost-vfx and the teams-cli command line (PR #244, together with TASK-0537).

- Network code runs against the local HTTPS test server: token grants, the Skype exchange, realm discovery, the NAA broker, Trouter negotiate, registrations and sessions. The tests check URLs, headers, bodies, error bodies and 4xx/5xx/429 handling.
- The TUI is driven with synthetic keys and rendered to ratatui's TestBackend; the Trouter socket runs against local WebSocket servers.
- Every file is at 80% or above except two, explained in the notes: src/main.rs (cargo-llvm-cov doesn't count the bin's test binary; its dispatch needs a live account) and config/portal_secret.rs at 76.5% (the Secret portal D-Bus call).
- Harness addition: MockServer::websocket_at and websockets_opened. Production behaviour is unchanged.
- Overall (Coverage run 47480550148): 87.93% of lines with the listed files left out, 75.28% with nothing left out. Floor raised to 87%.
<!-- SECTION:FINAL_SUMMARY:END -->
