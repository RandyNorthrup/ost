---
id: TASK-0467
title: >-
  Trouter lifecycle: registrar errors, endpoint publish/clear, read-liveness,
  parse each frame once
status: Done
assignee:
  - '@claude-q5'
created_date: '2026-12-03T04:18:00Z'
updated_date: '2026-12-03T11:29:00Z'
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
- [x] #1 An initial registrar failure ends the session with an error so the socket reconnects with backoff instead of staying deaf
- [x] #2 The call and Better Together endpoints are published only after registration succeeds and are cleared when that socket's session ends
- [x] #3 A missing or expired Skype token triggers a refresh before reconnecting
- [x] #4 The user.activity ack matches only its own id
- [x] #5 Each Trouter data frame is JSON-parsed once and gunzipped at most once; handlers receive its url and body
- [x] #6 A socket that receives nothing for ~90 s is treated as dead and reconnected
- [x] #7 Every connect_async call has a timeout
- [x] #8 Unit tests cover single parse, the read-liveness deadline on a silent socket, and registrar error propagation
- [x] #9 The Trouter session URL and registrar receive the Skype token only at Microsoft service addresses, and the socket opens only over https/wss (PR #166 threat model)
- [x] #10 Registrations are refreshed before their TTL even when the hourly rotation is deferred during a call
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

- Live check 3: a note-to-self sent as test3 from the CLI arrived as a gzip 3::: data frame, was answered with status 200, decoded once, and the desktop logged "chat push chats=1 new=0".
- Clippy (workspace, and desktop with test-harness) clean on testpc2; CI Build and test passed on the first push.
- Not done here (other batches): parse callTag once in backend.rs on_call_event; Trouter's bare reqwest::Client::new() (no request timeouts) belongs to the network plumbing batch.
- Latent, pre-existing: if another select! arm fires while recv() is awaiting its reply send, that frame is dropped (the send is not cancel-safe). The window is tiny; not changed here.

- Rebased onto main after #178/#174/#171. Conflict in trouter/mod.rs kept both sides (#178's defer_rotation/ROTATION_RETRY and this PR's internal-path helpers). Because #178 lets a session outlive the hourly rotation during a call, the TTL re-register timer is armed again for every session (no longer dead code); AC #5 reads accordingly.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Trouter lifecycle and push hot path (review batch Q5: H11.1-H11.5, perf C-10 Trouter part, PR #166 threat-model items). PR #176.

Changes:
- An initial registrar failure now ends the session, so the socket reconnects with backoff instead of reporting a deaf socket as connected. One register_endpoint handles connect and TTL refresh, and the refresh timer is armed only when the TTL ends before the 1 h rotation.
- The call and Better Together endpoints are published after registration and withdrawn when their session ends (compare-and-clear guard), on both the chat and personal calling sockets.
- A missing Skype token is refreshed too (is_none_or). The user.activity ack match is strict.
- A 3::: frame is decoded once in TrouterSocket::recv (DataFrame: id, url, body, body JSON), and the reply and every handler read it: 2 JSON parses and 1 gunzip per gzip frame, down from about 9-15 and 6. event_hub::ChatPush parses a chat push once for start_push.
- recv_live(90 s) is a read-liveness deadline on the handshake and both loops. The server answers each 30 s heartbeat with 8::.
- connect_with_timeout (20 s) wraps every connect_async.
- token_hosts check on the socket.io session URL and the registrar URL; the registrar check also accepts https hosts under .microsoft (communications.svc.cloud.microsoft, found live). Non-https/wss Trouter sockets are refused.

Tests: single parse (counted through a local WebSocket server), silent-socket deadline, pings keep it alive, registrar 500 and refused host, endpoint withdrawal, ack match, wss-only, ChatPush equals the free functions. Live on testpc2 (test3): registration, a stable connection, and a real chat push handled.
<!-- SECTION:FINAL_SUMMARY:END -->
