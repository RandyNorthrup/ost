---
id: TASK-0824
title: >-
  Calls: prove media over Teams relays (relay-only test switch; UDP, then TCP
  and TLS 443)
status: To Do
assignee: []
created_date: '2026-12-15T09:21:00Z'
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
- [ ] #1 A test-harness-only switch makes OST offer and use relay candidates only, as Teams does under its relay iceTransportPolicy; normal builds and runs are unchanged
- [ ] #2 Live, relay only over UDP: an Echo test call and a Meet now join connect with audio both ways, the selected pair through our relay
- [ ] #3 Live, UDP blocked: the same over TURN on TCP 443 and on TLS 443, including the 300 redirect
- [ ] #4 Tests cover the switch (only relay candidates offered, only relayed checks) and the TCP/TLS relay transports against a loopback TURN server
- [ ] #5 The personal-account (X-Skypetoken) relay path is recorded as untested
<!-- AC:END -->
