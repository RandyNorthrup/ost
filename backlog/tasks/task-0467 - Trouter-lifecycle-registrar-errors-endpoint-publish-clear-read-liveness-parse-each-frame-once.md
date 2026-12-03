---
id: TASK-0467
title: >-
  Trouter lifecycle: registrar errors, endpoint publish/clear, read-liveness,
  parse each frame once
status: In Progress
assignee:
  - '@claude-q5'
created_date: '2026-12-03T04:18:00Z'
updated_date: '2026-12-03T08:51:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check H11.1-H11.5 and C-10 on current main (H11.4 already landed in PR #167).
2. Registrar: one register_endpoint used at connect (error ends the session) and for TTL refresh; timer only when TTL < session age.
3. PublishedEndpoints guard: publish call/Better Together endpoints after registration, withdraw on session end (compare-and-clear).
4. is_none_or token refresh; strict 6:::<id> ack match.
5. DataFrame parsed once in TrouterSocket::recv (id, url, decoded body, body JSON); handlers take it. event_hub::ChatPush parses a chat push once for start_push.
6. recv_live: 90 s read-liveness deadline (frames, pings), also on the handshake.
7. connect_with_timeout (20 s) for every connect_async site.
8. Coordinator add-on: token_hosts check on the socket.io session URL and registrar URL; refuse non-https/wss Trouter sockets.
9. Unit tests; build/test on testpc; live check on testpc with test3.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main 86aa17b0: H11.1, H11.2, H11.3, H11.5 and C-10 still present; H11.4 (gunzip cap, wrapper depth) already fixed by PR #167, kept.
- Coordinator add-on (PR #166 threat model): token_hosts check before the socket.io session GET and the registrar POSTs; Trouter WebSocket refused unless https/wss at an allowlisted host.
- Unit tests: 40 trouter::/event_hub:: tests pass on testpc2.
- Live check 1 (testpc2, test3, offscreen) caught a real regression: the work negotiate names https://communications.svc.cloud.microsoft/registrar/noam/v3/registrations, not in the Teams token allowlist, so every session failed registration and reconnected with backoff. Fixed: the registrar check also accepts https hosts under the .microsoft TLD (Microsoft-owned). The network-plumbing batch may want this host in token_hosts too.
- Live check 2: registration (CDL, SkypeSpacesWeb, NextGenCalling + CDL 1.9 re-registration) succeeded, Trouter connected once and stayed up; user.activity acks 6:::1+[] / 6:::2+[] matched; the server answers each 30 s heartbeat with 8::, so the 90 s read-liveness window is three missed rounds and never fired.
<!-- SECTION:NOTES:END -->
