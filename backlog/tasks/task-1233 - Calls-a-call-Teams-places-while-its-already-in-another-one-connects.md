---
id: TASK-1233
title: 'Calls: a call Teams places while it''s already in another one connects'
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-27T00:12:00Z'
updated_date: '2027-01-01T04:45:00Z'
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
- [x] #1 As the controlled side, OST sends DTLS and media on the pair the peer nominates (USE-CANDIDATE); a nomination after our first ClientHello moves the retransmits and the media there
- [x] #2 Which kind of path was nominated (host, server-reflexive or relay) is in the log, without addresses
- [x] #3 Tests: a peer that nominates the second path that answered and answers DTLS only there connects; a nomination after the first ClientHello moves the retransmits; red on the old code
- [ ] #4 Live: Teams desktop, already in a call, calls OST (a consult call) and the call connects with sound both ways
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
How: a check of the caller's that is signed with our ICE password and carries USE-CANDIDATE names the path (PathFollow, src/calling/webrtc_audio.rs). DTLS goes there, also in the middle of the handshake, and the media with it; of several nominated paths the best-ranked wins (RFC 8445 8.1.1). Once the handshake is done the path stays, because the consent checks, the receiver reports, video and sharing each keep their own copy of it. Only when the caller is the controlling side, so for calls OST answers; a call OST places nominates by itself, as before.
- #1: a_call_follows_the_second_path_when_the_peer_nominates_it, a_nomination_after_our_first_client_hello_moves_the_retransmits, of_several_nominations_the_best_ranked_path_is_followed; what moves nothing: a_nomination_not_signed_with_our_password_moves_nothing, a_nomination_after_the_handshake_moves_nothing, switched_off_or_controlling_a_nomination_moves_nothing, without_a_nomination_the_first_path_that_answered_stays, only_a_controlling_check_nominates.
- #2: the_nomination_is_logged_by_the_kind_of_path_without_its_address.
- #3: the first two of these, against a peer that answers DTLS only on the path it nominated.
Run p1233a at 58fe1c1f1, the same commit before its rebases: clippy 3 ways without a warning, desktop 1724 and the engine's tests 5196 passed, 0 failed; six faults in four builds, red as predicted.
Built so far: #1 to #3. Open: #4, the live call. Until then it isn't shown that this was the reason for the two calls in the description. For that comparison a test-harness build can turn the following off with OST_ICE_FOLLOW_NOMINATION=0.

Run 1233b at 1233f0fad, the same code on main d1c55af45: cargo check of both crates and both clippys without a warning, 221 of the engine's ICE, DTLS and media tests and 73 of the desktop's call tests passed, 0 failed. With the nomination not read, four of the tests are red, the two of #3 among them (no DTLS handshake).
For the live call: never with OST on the PC whose Teams it calls. Between OST in the WSL of a PC and Teams on that same PC, 8 of 8 answered calls failed (2026-12-27 to 12-29: ICE came up, four ClientHellos went out, nothing came back). At least three of them were placed by OST, where this task changes nothing; between two PCs all 21 handshakes came up. Why is open; it is a matter of the test setup.
<!-- SECTION:NOTES:END -->
