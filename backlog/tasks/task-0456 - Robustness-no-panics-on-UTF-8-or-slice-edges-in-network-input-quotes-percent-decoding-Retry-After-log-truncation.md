---
id: TASK-0456
title: >-
  Robustness: no panics on UTF-8 or slice edges in network input (quotes,
  percent-decoding, Retry-After, log truncation)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T01:48:00Z'
updated_date: '2026-12-03T03:18:00Z'
labels:
  - robustness
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An independent review (Gemini, verified by Claude against 7b54ab60) found panics reachable from network input:
- H1a (high): a `<blockquote>` with no closing tag in chat content made `split_flow` (src/api/messages.rs) cut the quote 13 bytes before the end, inside a multi-byte character. Any chat member can send one.
- H1b: the percent-decoders (13 copies) sliced `&s[i + 1..i + 3]` after a `%`, which panics on "%aé"; messages.rs runs it on URIObject text from chat content.
- H1c: Retry-After `Duration::from_secs_f64(1e20)` panics (client.rs); outbox.rs `s * 1000` overflows.
- H1d: service bodies logged with `&body[..body.len().min(N)]` panic when byte N is inside a character.
- H18: the TUI search bar panics at terminal widths 3 to 4 (no room for the query).
Also audit other byte-index slices on network strings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A chat message with an unclosed blockquote and multi-byte text loads without a panic, and its quote keeps all its text
- [x] #2 One shared percent decoder (lenient and strict) replaces every copy; "%aé" no longer panics anywhere
- [x] #3 Retry-After of any size (1e20, u64::MAX) neither panics nor overflows
- [x] #4 Log truncation of service bodies uses one shared truncate_utf8 at every listed site
- [x] #5 TUI search bar renders at widths 3 and 4 without a panic
- [x] #6 Other byte-index slices on network strings found by an audit are fixed or listed in the PR
- [x] #7 Each fixed panic has a unit test with the input that used to panic
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Shared src/text.rs: floor_char_boundary, truncate_utf8, percent_decode (lenient), percent_decode_strict, with tests.
2. H1a: strip_suffix for the quote body in split_flow; test via view_of with an unclosed quote.
3. H1b: replace all percent-decoder copies with the shared helpers.
4. H1c: try_from_secs_f64 in client.rs retry_after; saturating_mul in outbox.rs.
5. H1d: truncate_utf8 at every listed log site (not sdp_compress.rs: other agent).
6. H18: early return in render_search_bar when avail == 0.
7. Audit other slices; fix reachable ones, list the rest.
8. Tests on a build box / ghbuild, PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked every finding on main 6a611f67 (after v0.4.2): all still present.
- H1a blast radius: view_of runs in read_timeline_page, which the desktop calls from runtime().spawn(load_messages) (reload_messages) and load_thread. The panic ends only that tokio task. Tokio swallows it (nobody awaits the JoinHandle), so the qt.queue callback that sets messages_json never runs: that chat or post never finishes loading and panics again on every open. The rest of the app keeps running (no panic hook or panic=abort in the desktop). The one Qt-thread caller is apply_roamed (your own roamed drafts); a panic there crosses the cxx-qt FFI boundary and aborts the app.
- H1a input: `<blockquote>` + 10 x "é", unclosed: the body was sliced at len-13, mid-character.
- H1c: a finite but huge Retry-After (1e15) also panicked later in chat_sync (`now + wait` overflows Instant), so retry_after caps any wait at a day.
- floor_char_boundary: std (stable since 1.91; CI clippy runs 1.93).
- Not touched (another agent owns the file): src/calling/sdp_compress.rs:57 `&sdp[..sdp.len().min(20)]`, the same H1d pattern.
- Lib tests on testpc1: 1259 passed.

- Also fixed in the audit: incoming.rs call-refusal body (String::truncate(300)), list_rows.rs serverurl.progid u[1..], video_effects.rs parse_hex, calendar.rs recurrence date d[..10]. Each has a test with the input that used to panic.
- Desktop tests on testpc1 (video_effects, teams_link, link_gate): 25 passed. PR #163 CI green at cd3d874c (clippy, build and test, CodeQL).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Panics on network input, from the verified review batch 2 (H1a to H1d, H18), are fixed. PR #163.

Changes:
- New src/text.rs: `percent_decode` (lenient), `percent_decode_strict` and `truncate_utf8` (str::floor_char_boundary), with tests.
- H1a (high): an unclosed `<blockquote>` in a chat message no longer panics in split_flow (strip_suffix), and the quote keeps all its text. Before, the panic ended the chat load task, so the chat never finished loading; on the Qt thread (roamed drafts) it would have aborted the app.
- H1b: 14 private percent decoders, plus the ones in find.rs and tab_add.rs, now use the shared decoder. "%aé" no longer panics, and names with a literal "&" are no longer cut short (the form_urlencoded copies did that).
- H1c: Retry-After uses try_from_secs_f64, capped at a day (chat_sync adds the wait to an Instant). Outbox uses saturating_mul.
- H1d: every listed log site, plus recorder.rs, uses truncate_utf8. editor.rs:334 is unchanged (refuted).
- H18: the TUI search bar returns early when it has no width left.
- Audit fixes: incoming.rs, list_rows.rs, video_effects.rs, calendar.rs.

Left over: src/calling/sdp_compress.rs:57 `&sdp[..sdp.len().min(20)]` is the same H1d pattern, in a file another agent owns.

Tests: lib 1259 passed and desktop filtered 25 passed on testpc1; CI green on PR #163.
<!-- SECTION:FINAL_SUMMARY:END -->
