---
id: TASK-0824
title: >-
  Calls: prove media over Teams relays (relay-only test switch; UDP, then TCP
  and TLS 443)
status: In Progress
assignee: []
created_date: '2026-12-15T09:21:00Z'
updated_date: '2026-12-15T09:40:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0804 (#581) gathers relay candidates from Teams relays, but both live runs (winpc NAT WSL and testpc1) connected directly, so media never went through the relay. Prove the relayed path: a test-harness-only switch that offers relay candidates only (Teams iceTransportPolicy "relay", used for NoDirectConnection), then an Echo test call and a Meet now join with audio both ways over UDP, and then, with UDP blocked, over TCP and TLS on 443 (including the 300 Try Alternate redirect). The personal-account (X-Skypetoken) relay path stays noted as untested.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test-harness-only switch makes OST offer and use relay candidates only, as Teams does under its relay iceTransportPolicy; normal builds and runs are unchanged
- [ ] #2 Live, relay only over UDP: an Echo test call and a Meet now join connect with audio both ways, the selected pair through our relay
- [ ] #3 Live, UDP blocked: the same over TURN on TCP 443 and on TLS 443, including the 300 redirect
- [x] #4 Tests cover the switch (only relay candidates offered, only relayed checks) and the TCP/TLS relay transports against a loopback TURN server
- [x] #5 The personal-account (X-Skypetoken) relay path is recorded as untested
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Code part (PR from calls-relay-only):
- Teams 26304 evidence:
  - calling-pluginless `setSessionIceTransportPolicy(t)` maps `connectionType` "NoDirectConnection" to `ICE_TRANSPORT_POLICY.relay` (otherwise `all`).
  - `getIceTransportPolicy()` returns `settings.iceTransportPolicyForced || all`; the forced config value wins over the API one.
  - `get useStun(){return this._useStun&&this.configProvider.getIceTransportPolicy()!=="relay"}`: no STUN under relay.
  - `new RTCPeerConnection({iceServers, iceTransportPolicy: getIceTransportPolicy(), …})`: the browser then gathers, offers and checks relay candidates only.
- Switch: `OST_ICE_TRANSPORT_POLICY=relay`, read through `crate::dev_env`, so only test-harness builds (teams-cli `dev-hooks`) see it; normal builds never read it. Under it:
  - `relays::gather` skips STUN;
  - `LocalAudio::prepare` offers only the relay candidate, and fails at once without one ("ICE transport policy relay: no relay candidate was gathered");
  - the session sends no checks straight from the socket;
  - `MediaSocket::relay_only` refuses direct sends and drops direct datagrams;
  - the session skips the 600 ms wait for a better direct path.
- Second switch: `OST_TURN_TRANSPORTS=udp,tcp,tls` (any subset, test-harness only) limits the relay transports, to prove TCP or TLS 443 without blocking UDP.
- Transport order is Teams': UDP 3478, TCP 443, TLS 443 are tried at once, and UDP is kept if it answers within 1 s. 300 Try Alternate is followed on all three, reconnecting to the alternate on the same transport, with TLS checked against the relay's name.
- Log lines (info):
  - `ICE transport policy relay (test harness): relay candidates only`
  - `TURN: relay transports limited (test harness)`
  - `TURN: the relay redirects from=… to=…`
  - `TURN allocated relay=… lifetime=… transport=Tcp|Tls|Udp`
  - `relayCandidate priority=… transport=…` (184548351 UDP, 174846975 TCP, 174455295 TLS)
  - `ICE: relay permissions for the peer granted=… of=…`
  - `ICE connected through our relay peer=… (through our relay) transport=… server=… relay_only=true`
- Tests, against the loopback TURN server, which now also serves TLS with a run-time certificate that test builds trust:
  - data relayed both ways over UDP, TCP and TLS;
  - 300 redirect over TCP and TLS;
  - TLS chosen when UDP and TCP refuse;
  - the relay policy offers only the relay candidate, asks no STUN, and fails without a relay;
  - transport limits;
  - MediaSocket under the relay policy;
  - a session whose media goes through the relay although the peer's direct address is in its answer.
  On testpc1, `cargo test --lib --features audio,video -- calling::`: 1075 passed.
- AC #5: the personal-account (X-Skypetoken) relay path is still untested live. The TRAP request's X-Skypetoken form is unit-tested only.
<!-- SECTION:NOTES:END -->
