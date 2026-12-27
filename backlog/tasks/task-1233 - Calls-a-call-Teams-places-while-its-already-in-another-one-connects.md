---
id: TASK-1233
title: 'Calls: a call Teams places while it''s already in another one connects'
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-27T00:12:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST answers a call that Teams desktop places while it is already in another call (a consult call from "Start a call"); the media answer and the acceptance go through, ICE answers on several paths, but Teams never answers our DTLS handshake and OST hangs up after 10 s ("DTLS handshake timed out (as the client, 0 datagrams from the peer)"). Seen twice on 2026-12-26 (Teams desktop on testpc1 as test1, OST as test3 in the same PC's WSL); a plain call over the same path connected three hours earlier. OST takes the first path that answers ICE for DTLS and media; as the controlled side it should follow the pair Teams nominates (USE-CANDIDATE), also when the nomination comes after our first ClientHello. A second candidate is the final answer missing from our call acceptance (TASK-1231).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 As the controlled side, OST sends DTLS and media on the pair the peer nominates (USE-CANDIDATE); a nomination after our first ClientHello moves the retransmits and the media there
- [ ] #2 Which kind of path was nominated (host, server-reflexive or relay) is in the log, without addresses
- [ ] #3 Tests: a peer that nominates the second path that answered and answers DTLS only there connects; a nomination after the first ClientHello moves the retransmits; red on the old code
- [ ] #4 Live: Teams desktop, already in a call, calls OST (a consult call) and the call connects with sound both ways
<!-- AC:END -->
