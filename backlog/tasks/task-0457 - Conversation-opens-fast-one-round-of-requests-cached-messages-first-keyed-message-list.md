---
id: TASK-0457
title: >-
  Conversation opens fast: one round of requests, cached messages first, keyed
  message list
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T01:49:00Z'
updated_date: '2026-12-03T03:27:00Z'
labels:
  - performance
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy: opening and loading a conversation "takes forever". From clicking a chat to its messages on screen (and scrolling back to older pages), measure where the time goes and remove the biggest costs, keeping behaviour identical (read receipts, edits, reactions, threads, scroll position, unread jump, search-in-chat).

Starting findings (verified on 7b54ab60, perf review C-10/M-3/C-4): reload_messages has no single-flight, so each push to the open chat runs a full load; view_of sanitizes twice and parses mentions three times; messages_json re-serializes every loaded page on each change; Conversation.qml hands ListView a fresh JS array, so every visible delegate is destroyed and recreated; a thread pane runs an O(N^2) filter per delegate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Debug-level timing logs (target ost_perf, no message content or tokens) cover the click, each request in load_messages, per-message processing, serialization, QML JSON.parse and annotate, and delegate creation
- [ ] #2 A before/after breakdown for three chats of different sizes, three runs each, cold and warm, on a test PC, is in the notes
- [ ] #3 load_messages makes its independent requests in one concurrent round (no duplicate conversation read), and images download concurrently
- [ ] #4 Reopening a chat shows its last loaded messages at once, then refreshes
- [ ] #5 reload_messages is single-flight per chat with an again flag
- [ ] #6 An update to the open chat keeps unchanged message delegates (keyed, incremental list model); the thread pane's replies count is computed once, not per delegate
- [ ] #7 Read receipts, edits, reactions, threads, scroll position, unread jump and search-in-chat behave as before (conversation harnesses pass)
- [ ] #8 view_of reads a message's mentions once (its two sanitize passes, which make different output, measured under 0.5 ms a message in all and kept)
- [ ] #9 A chat's messages start loading before the views switch to it (the switch's QML work overlaps the requests)
- [ ] #10 Rarely used message chrome (hover bar, link preview, forward and attendance cards, tooltips) is made only when needed; pictures decode at the size shown
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## Before: where the time goes (v0.4.2 + timing only, b4d86510)

Setup: testpc2 WSL (Ubuntu 26.04, WSLg, 12 threads; other agents' builds were running, so GUI-thread numbers are noisy), profile test2 (OST Test 2). `--open-perf` opens three chats in turn: large = a 1:1 with 55 messages, medium = OST group test (18 shown), small = a group chat with 2. Three fresh processes; in each, round 1 opens each chat for the first time in the process (cold), round 2 reopens it (warm). RUST_LOG=ost_perf=debug. Median ms (range for shown/settled).

| stage | large cold | large warm | medium cold | medium warm | small cold | small warm |
|---|---|---|---|---|---|---|
| **click to messages on screen** | 8229 (5638-12796) | 2644 (2511-2890) | 3347 (2551-4169) | 2582 (2281-2709) | 2076 (1558-2298) | 1583 (1458-1886) |
| settled (load and follow-ups done) | 12739 | 2740 | 3250 | 2706 | 2500 | 2000 |
| click to load started (GUI thread: currentChatId, chatOpened, messages "[]") | 367 | 739 | 1156 | 1192 | 678 | 693 |
| TeamsClient::new | 44 | 46 | 54 | 49 | 56 | 50 |
| req: my read horizon (first, alone) | 240 | 303 | 384 | 379 | 621 | 241 |
| req: page / conversation facts (together, 2nd round; facts is the same URL as the horizon) | 376 / 77 | 438 / 115 | 235 / 127 | 186 / 212 | 116 / 117 | 111 / 64 |
| req: peer horizon / rc metadata / pins (3rd round) | 77 / 77 / 50 | 133 / 120 / 80 | 99 / 124 / 122 | 106 / 106 / 114 | 102 / 120 / 117 | 113 / 69 / 165 |
| page body read+parse / view_of for all | 65 / 24 | 117 / 26 | 83 / 26 | 48 / 11 | 0 / 1 | 0 / 1 |
| images (sequential) / localize / serialize | 0 / 26 / 8 | 0 / 43 / 8 | 0 / 13 / 8 | 0 / 12 / 4 | 0 / 1 / 0 | 0 / 1 / 0 |
| load done (since click) | 1859 | 1754 | 2087 | 2037 | 1871 | 1386 |
| result applied on GUI thread (since click) | 11349 | 1937 | 2090 | 2037 | 1871 | 1392 |
| set messages_json (synchronous QML: parse, annotate, model reset) | - | 743 | 756 | 475 | 155 | 141 |
| QML JSON.parse / annotate() | 6 / 24 | 9 / 7 | 4 / 6 | 3 / 1 | 1 / 1 | 0 / 1 |
| first frame after the model (delegates made) | 3086 (9) | 713 (9) | 1239 (5) | 518 (5) | 198 (1) | 183 (1) |

What it says:
- Three request rounds in a row (read horizon, then page + facts, then horizons/rc/pins): about 0.8-1.1 s of network before anything can show. The read horizon and the facts are the same GET.
- The GUI thread spends 0.4-1.2 s on the switch itself (QML reacting to currentChatId and to messages_json "[]") before the load is even spawned.
- Delegates: about 80 ms per message delegate (9 delegates ~700 ms), and every update (push, receipts, older page) resets the model and makes them all again.
- The first chat opened after start waits ~9 s for the GUI thread (start-up work), not for the network.
- JSON.parse, annotate(), serialization and view_of (double sanitize, three mention parses) are each under ~25 ms for these sizes; not where the time goes.
- None of the three has older pages (all under 200 messages), so scroll-back is measured separately.
<!-- SECTION:NOTES:END -->
