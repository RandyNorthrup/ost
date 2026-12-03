---
id: TASK-0464
title: >-
  Review fixes: room remote sessions, Better Together proximity, msteams links,
  sign-in and desktop hand-offs
status: Done
assignee:
  - '@claude-q15'
created_date: '2026-12-03T02:16:00Z'
updated_date: '2026-12-03T03:30:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Security review batch 9 (security-verified.md: H-10, M-08.4, M-02.1, L-03 rest), re-checked on main 6a611f67.

- H-10: the room keeps accepted remote sessions after the meeting ends and never limits wrong pairing salts.
- M-08.4: Better Together takes a phone's own `wired` claim, or a matching salt of 0 before any beacon was heard, as proof it is near.
- M-02.1: an `msteams:` link without `//` can glue text onto teams.microsoft.com (`msteams:.evil.com/x`, `msteams:@evil.com/x`).
- L-03: the Secret portal's failure is cached for the run; the autostart Exec= path is not escaped; open_file checks only an https prefix; ShowItems gets a hand-made file:// URI; spa code_from reads `error` before `state`; a sign-in subframe can consume the pending sign-in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A room drops its remote sessions when its meeting ends or changes, and runs commands only for sessions of the meeting it is in
- [x] #2 A room drops a remote session after 3 wrong pairing salts
- [x] #3 Better Together ignores a phone's self-asserted wired connection and never takes salt 0 as proof of proximity
- [x] #4 An msteams: link without // is refused unless what follows the colon is empty or starts with / or ?, and Teams addresses always have a / between host and path
- [x] #5 The Secret portal's secret is cached only on success; failures are retried with a backoff
- [x] #6 The autostart entry's Exec= path is escaped per the Desktop Entry spec and a path with a newline or control character is refused
- [x] #7 open_file hands only links link_gate classifies as web to the browser
- [x] #8 Open containing folder passes ShowItems a percent-encoded file:// URI
- [x] #9 The browser sign-in checks state before reporting an error, and only main-frame navigations answer it
- [x] #10 Unit tests cover every guard
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check each finding on main 6a611f67 (all still present).
2. room_remote: bind sessions to the meeting thread, prune when the call ends/changes, refuse commands outside it; drop after 3 bad salts.
3. better_together: drop the wired shortcut; salt 0 never proves proximity.
4. teams_link: msteams: without // needs empty, / or ?; web_address() always puts / after the host.
5. portal_secret: cache only Some, retry with doubling backoff (5 s to 5 min).
6. backend.rs: Desktop Entry Exec= escaping, percent-encoded file:// for ShowItems, link_gate::classify in open_file.
7. spa code_from: state before error; SignIn.qml: only main-frame navigations answer (rule in sign_in_nav.mjs).
8. Unit/JS tests for every guard; CI.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main 6a611f67: all items still present (none already fixed).
- room_remote: sessions keep the meeting thread; pruned every 500 ms tick when the call is no longer connected/connecting in that thread; room_command refuses and drops otherwise; 3 bad salts drop the session (pair also unpairs on a bad salt).
- better_together: wired claim (capabilities WIRED_CONNECTION) no longer skips the scan, including keep_alive_round; salt_proves_near needs current != 0.
- teams_link: msteams: without // must be empty or start with / or ?; web_address() used by route() and the in-app arm.
- portal_secret: Retry {failures, not_before}; 5 s doubling to 5 min; only Some cached (OnceLock<Vec<u8>>).
- spa code_from: state first. SignIn.qml: rule moved to qml/sign_in_nav.mjs (node test), new signInReturnAddress invokable. Main.qml renewView left alone (hidden, loads only Microsoft's silent-renewal page; Main.qml is other batches' file).
- backend.rs: desktop_exec_arg, file_uri, browser_file_link + desktop_hand_off_tests.
- No live check: room remote / Better Together need a Rooms controller or Teams phone, which the lab lacks; guards are unit-tested.
- CI green on c6005b25 (all new tests ran and passed); Codex code + security review clean at c6005b25.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixes security review batch 9 (H-10, M-08.4, M-02.1, L-03 rest), PR #164.

- Room remote: sessions are bound to their meeting thread and dropped when the call ends or the room changes meeting; commands outside the meeting are refused; 3 wrong pairing salts drop a session.
- Better Together: a phone's self-asserted wired connection no longer counts as proximity, and salt 0 never proves it.
- msteams: links without // must be empty or start with / or ?; Teams web addresses always have / between host and path (msteams:.evil.com/x and msteams:@evil.com/x are refused).
- Secret portal: only a secret is cached; failures retry with a 5 s to 5 min doubling backoff.
- Browser sign-in: state is checked before error; only main-frame navigations answer the sign-in.
- Autostart Exec= escaped per the Desktop Entry spec (control characters refused); ShowItems gets a percent-encoded file:// URI; open_file uses link_gate::classify.

Tests: Rust unit tests in room_remote, better_together, teams_link, portal_secret, spa and backend::desktop_hand_off_tests; desktop/tests/sign_in_nav.test.mjs. No live check (needs Rooms/phone hardware).
<!-- SECTION:FINAL_SUMMARY:END -->
