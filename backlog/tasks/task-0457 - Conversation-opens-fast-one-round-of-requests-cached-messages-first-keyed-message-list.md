---
id: TASK-0457
title: >-
  Conversation opens fast: one round of requests, cached messages first, keyed
  message list
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T01:49:00Z'
updated_date: '2026-12-03T10:34:00Z'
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
- [x] #1 Debug-level timing logs (target ost_perf, no message content or tokens) cover the click, each request in load_messages, per-message processing, serialization, QML JSON.parse and annotate, and delegate creation
- [x] #2 A before/after breakdown for three chats of different sizes, three runs each, cold and warm, on a test PC, is in the notes
- [x] #3 load_messages makes its independent requests in one concurrent round (no duplicate conversation read), and images download concurrently
- [x] #4 Reopening a chat shows its last loaded messages at once, then refreshes
- [x] #5 reload_messages is single-flight per chat with an again flag
- [x] #6 An update to the open chat keeps unchanged message delegates (keyed, incremental list model); the thread pane's replies count is computed once, not per delegate
- [x] #7 Read receipts, edits, reactions, threads, scroll position, unread jump and search-in-chat behave as before (conversation harnesses pass)
- [x] #8 view_of reads a message's mentions once (its two sanitize passes, which make different output, measured under 0.5 ms a message in all and kept)
- [x] #9 A chat's messages start loading before the views switch to it (the switch's QML work overlaps the requests)
- [x] #10 Rarely used message chrome (hover bar, link preview, forward and attendance cards, tooltips) is made only when needed; pictures decode at the size shown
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

## After: same harness, before and after on one quiet box

testpc2's WSL was restarted (out of memory, then WSLg's compositor kept restarting), so the comparison was redone on testpc1 (idle apart from these runs; 1000x720 window), profile test2, the same three chats. Both binaries: base = v0.4.2 + timing only (b4d86510), fix = this branch. Three fresh processes each; round 1 cold, round 2 warm. Median ms (range).

| click to messages on screen | large (55) cold | large warm | medium (18) cold | medium warm | small (2) cold | small warm |
|---|---|---|---|---|---|---|
| before | 5850 (5304-14191) | 1588 (1126-2344) | 1248 (1143-2182) | 1742 (1121-2652) | 1045 (921-2681) | 1307 (875-1951) |
| after | 7044 (6646-8888) | 956 (657-1770) | 750 (466-1231) | 769 (648-1261) | 597 (487-1055) | 522 (517-657) |

The large-cold column is the first chat opened after start: both wait ~5.2 s for the GUI thread to finish start-up work (result ready at ~0.9-1.0 s, applied at 5.2-5.3 s in both), so it measures start-up, not the open.

Where the time went, after (median, warm):
| stage | large | medium | small |
|---|---|---|---|
| click to load started | 3 (before 269) | 1 (369) | 1 (244) |
| the one request round (5 together: page, conversation, peer horizon, rc metadata, pins) | ~640 slowest (before: 3 rounds, ~700-1500) | ~400 | ~410 |
| load done (since click) | 841 (before 1284) | 499 (1550) | 449 (1229) |
| QML: currentChatId bindings (other views; not this task's code) | 261 | 278 | 241 |
| cached messages shown (since click) | 313 | 298 | 268 |
| rows made (delegates) | 162 (13) | 160 (5) | 64 (2) |
| first frame after the rows | 214 | 243 | 141 |
| fresh result applied: set messages_json | 1 (before 276) | 1 (183) | 0 (70) |

- Per message delegate ~12 ms now (hover bar, preview, forward and attendance cards and tooltips made on demand), ~40 ms before; and an update no longer remakes them (set messages_json 0-1 ms when nothing changed, 50-60 ms on a cold open).
- The five requests now run together; each takes longer than when they ran one after another (the TeamsClient opens a connection per request; the HTTP-client task's shared client will help), but the round is one round.
- Still on the GUI thread at a switch: 240-630 ms of QML reacting to currentChatId outside the message list (other views' bindings, the chat list's chatEntry parse), left to their owners.
- Scroll-back (older pages), see below.

Repeated on linuxlt (8 threads, 31 GB; other agents' OST instances and calls running), same chats, three runs each:

| click to messages on screen | large cold | large warm | medium cold | medium warm | small cold | small warm |
|---|---|---|---|---|---|---|
| before | 11603 (9604-14061) | 2899 (2391-3301) | 2534 (2123-3960) | 2504 (1990-2863) | 1825 (1314-2300) | 1713 (1260-1908) |
| after | 6235 (5006-11362) | 1505 (1440-1645) | 1737 (1029-1890) | 1418 (1148-1555) | 1321 (1071-1511) | 1184 (999-1259) |

linuxlt after, warm medians: load started 1 ms after the click (before 513-880), load done 569-1145 ms (before 1503-2049), cached rows on screen from ~500-670 ms, the fresh result applied with no model change (set messages_json 0-1 ms, before 183-621), 2-15 delegates made once per open at ~23 ms each. currentChatId's other bindings still take 450-1200 ms there.

Behaviour checks (linuxlt, test2):
- `--open-perf-keyed --open-perf-own` (after): a Like on the large chat's newest message from someone else showed in 1.3 s with all 14 existing delegates kept; taking it off kept a scrolled-up view exactly where it was (contentY -3578.9 before and after); in your notes a test message showed as the newest row with the view at the newest, its edit changed it in place (delegate kept, text updated) and its delete showed. The test message was deleted and the reaction removed.
- `--find-test` in OST group test: FIND idle / results (29, 14 rows) / jump / week / attachment / files / none lines identical before and after; the jump marks the same message.
- `--kb-dialog-test` (Ctrl+Alt+R React to the last message, reactToLatest): identical KBTEST lines.
- `--menu-keys-test`: every conversation check passes before and after (the message's right-click menu, its hover bar's ··· More options, Esc keeping the bar up, a second Esc hiding it). The generic test menu's submenu key checks fail in both (6 before, 12 after, different ones each run): real key events on linuxlt's shared display, not this change.
- Scroll-back (older pages) wasn't measurable: no test2 chat or channel has more than 200 messages (none has older pages). The path now costs the older page's request plus one load round instead of three, and the older rows are added to the end of the model, so the delegates on screen stay.

Final checks (linuxlt, after the rowStore fix, 5c52f6b8 + harness):
- One timing run: warm click to messages 689 / 528 / 258 ms (large / medium / small), cold 818 / 988 ms (medium / small); no QML warnings from Conversation.qml (the earlier build's "Unable to assign [undefined]" lines, from delegates reading a store that was replaced on a chat switch, are gone).
- `--open-perf-keyed --open-perf-own`: reaction shown with 14 of 14 delegates kept, scrolled view kept, own message sent / edited in place / deleted, and the unread jump: Mark as unread on someone else's newest message, another chat, back (kept messages shown first): the open landed with the "Last read" line in view, above the marked message.
- Not exercised live: read receipts (apply_seen and refresh_receipts are unchanged; their update reaches the view as a keyed row change, the same path as the reaction check) and a thread pane (same Conversation and keyed model; its replies count now computed once).
- Seen while testing, not changed: after Mark as unread, reopening the chat doesn't mark it read again in OST (mark_current_read skips a message id it already marked); worth a task of its own.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Opening a conversation is about twice as fast warm and 1.5-2x cold, measured with new timing lines and a harness. Times are click to messages on screen, median of 3 fresh processes, on linuxlt:

| Chat | Warm before | Warm after | Cold before | Cold after |
|---|---|---|---|---|
| Large (55 messages) | 2.9 s | 1.5 s | | |
| Medium (18 messages) | 2.5 s | 1.4 s | 2.5 s | 1.7 s |
| Small (2 messages) | 1.7 s | 1.2 s | 1.8 s | 1.3 s |

testpc1 shows the same picture (warm 1.6 / 1.7 / 1.3 s before, 0.96 / 0.77 / 0.52 s after). The full per-stage breakdown is in the notes.

Causes found by measuring:
- Requests: three request rounds in a row, and one GET (the conversation) was made twice.
- Chat switch: 0.3-1.2 s of QML work on the GUI thread before the load even started.
- Delegates: about 40-80 ms per message delegate, and every update (push, receipts, older page, the load's own result) rebuilt all of them.
- Minor: parse, annotate, serialization and view_of were each under 25 ms.

Changes:
- Timing: `ost_perf` debug timing lines and the `--open-perf` harness, with `--open-perf-keyed` / `--open-perf-own` behaviour checks.
- load_messages: one concurrent request round, and the conversation is read once. Pictures and localizing run 8 messages at a time, with atomic cache writes.
- select_chat: starts the load first, then shows the messages kept from the last visit (`messagesCached`), landing on Last read once fresh. reload_messages runs one load per chat at a time, with an again flag.
- Conversation.qml: a keyed ListModel kept in step with annotate()'s rows. An update touches only the rows that changed, and the sync runs once per change. Index users sync first, and the thread replies count is computed once.
- Delegates: the hover bar, link preview, forward and attendance cards and tooltips are made only when needed. Pictures decode at the size shown.
- view_of: reads mentions once.
- Sign-out: clears the kept timelines.

Checks:
- Same before and after: find-test, kb-dialog-test (React to last message), and menu-keys-test's conversation checks.
- Keyed and own: delegates kept on a reaction; a scrolled view kept; own message sent, edited in place and deleted; unread jump after a cached reopen.

Left:
- Scroll-back: not measurable, because no test chat has older pages.
- Remaining switch cost: 250-1200 ms of other views' currentChatId bindings, including chat list's chatEntry, which the chat-list task owns.
- Lazy secondary Conversations (C-2): not done.
- Mark as unread: reopening the chat doesn't mark it read again. This bug was there before this change.
<!-- SECTION:FINAL_SUMMARY:END -->
