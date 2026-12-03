---
id: TASK-0467
title: >-
  Trouter lifecycle: registrar errors, endpoint publish/clear, read-liveness,
  parse each frame once
status: In Progress
assignee:
  - '@claude-q5'
created_date: '2026-12-03T04:18:00Z'
updated_date: '2026-12-03T04:18:00Z'
labels:
  - trouter
  - review-fix
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review-fix batch Q5 (overall-verified H11.1-H11.5, perf C-10 Trouter part).

- H11.1: an initial registrar failure was logged and swallowed, so the socket reported Connected but received no pushes or calls until the 1 h session rotation.
- H11.2: the call endpoint (CURRENT_ENDPOINT) was published before connect/handshake/registration and never cleared when the chat socket dropped, so calls placed during a reconnect used a dead callback URL; the Better Together endpoint likewise.
- H11.3: a missing Skype token skipped the refresh (`is_some_and` instead of `is_none_or`).
- H11.4: gunzip cap and wrapper depth limit (already landed in PR #167 / TASK-0460).
- H11.5: the user.activity ack match `6:::{id}` also matched `6:::{id}0...`; the work re-register timer (86370 s) outlived the 1 h session and never fired.
- C-10: each 3::: frame was parsed 9-15 times and gunzipped 6 times; a half-open socket went ~15 min undetected; connect_async had no timeout.

Built so far: PR #167 added the 16 MiB gunzip cap, chat_event_json depth limit, ost/ callAgentPath filter.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An initial registrar failure ends the session with an error so the socket reconnects with backoff instead of staying deaf
- [ ] #2 The call and Better Together endpoints are published only after registration succeeds and are cleared when that socket's session ends
- [ ] #3 A missing or expired Skype token triggers a refresh before reconnecting
- [ ] #4 The user.activity ack matches only its own id
- [ ] #5 Registrations are refreshed before their TTL only when that comes before the session rotation (no dead timer)
- [ ] #6 Each Trouter data frame is JSON-parsed once and gunzipped at most once; handlers receive its url and body
- [ ] #7 A socket that receives nothing for ~90 s is treated as dead and reconnected
- [ ] #8 Every connect_async call has a timeout
- [ ] #9 Unit tests cover single parse, the read-liveness deadline on a silent socket, and registrar error propagation
<!-- AC:END -->
