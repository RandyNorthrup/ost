---
id: TASK-0464
title: >-
  Review fixes: room remote sessions, Better Together proximity, msteams links,
  sign-in and desktop hand-offs
status: In Progress
assignee:
  - '@claude-q15'
created_date: '2026-12-03T02:16:00Z'
updated_date: '2026-12-03T02:21:00Z'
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
- [ ] #1 A room drops its remote sessions when its meeting ends or changes, and runs commands only for sessions of the meeting it is in
- [ ] #2 A room drops a remote session after 3 wrong pairing salts
- [ ] #3 Better Together ignores a phone's self-asserted wired connection and never takes salt 0 as proof of proximity
- [ ] #4 An msteams: link without // is refused unless what follows the colon is empty or starts with / or ?, and Teams addresses always have a / between host and path
- [ ] #5 The Secret portal's secret is cached only on success; failures are retried with a backoff
- [ ] #6 The autostart entry's Exec= path is escaped per the Desktop Entry spec and a path with a newline or control character is refused
- [ ] #7 open_file hands only links link_gate classifies as web to the browser
- [ ] #8 Open containing folder passes ShowItems a percent-encoded file:// URI
- [ ] #9 The browser sign-in checks state before reporting an error, and only main-frame navigations answer it
- [ ] #10 Unit tests cover every guard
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
