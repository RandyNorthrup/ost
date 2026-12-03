---
id: TASK-0456
title: >-
  Robustness: no panics on UTF-8 or slice edges in network input (quotes,
  percent-decoding, Retry-After, log truncation)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T01:48:00Z'
updated_date: '2026-12-03T01:48:00Z'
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
- [ ] #1 A chat message with an unclosed blockquote and multi-byte text loads without a panic, and its quote keeps all its text
- [ ] #2 One shared percent decoder (lenient and strict) replaces every copy; "%aé" no longer panics anywhere
- [ ] #3 Retry-After of any size (1e20, u64::MAX) neither panics nor overflows
- [ ] #4 Log truncation of service bodies uses one shared truncate_utf8 at every listed site
- [ ] #5 TUI search bar renders at widths 3 and 4 without a panic
- [ ] #6 Other byte-index slices on network strings found by an audit are fixed or listed in the PR
- [ ] #7 Each fixed panic has a unit test with the input that used to panic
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
