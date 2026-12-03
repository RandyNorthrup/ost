---
id: TASK-0466
title: Fuzz every parser of network and peer input (cargo-fuzz)
status: In Progress
assignee:
  - '@q21-fuzz-agent'
created_date: '2026-12-03T02:22:00Z'
updated_date: '2026-12-03T02:34:00Z'
labels:
  - security
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Q21 of the enterprise-grade review: libFuzzer targets (cargo-fuzz, nightly only) for the parsers that read input from the network or from other people, so malformed packets, frames, messages and links cannot crash or hang OST. Covers SDP compress/inflate and SDP parsing, SRTP/SRTCP unprotect, STUN, RTP/RTCP/TWCC, H.264 FU-A reassembly, Trouter frames (data_frame_body, gunzip, chat_event_json), the message HTML sanitizer (sanitize_core, strip_html, body_for_display), every percent_decode helper, teams_link routing, adaptive-card JSON, calendar/EWS parsing and redact.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A fuzz/ crate (own workspace, nightly only) has a cargo-fuzz target for each parser listed in the description; private functions are reachable only through a fuzzing feature, with no behaviour change
- [ ] #2 Each target's seed corpus comes from the existing test fixtures
- [ ] #3 Each target ran for at least 30 minutes on a test box or hosted CI runner; every crash, hang or OOM is minimized, kept as a regression input and written up (target, input, stack, root cause)
- [ ] #4 Crashes in files no other batch owns are fixed with unit tests; crashes in files owned by other in-flight batches are reported for routing, not fixed here
- [ ] #5 A scheduled fuzz workflow (weekly and workflow_dispatch) runs every target for a few minutes and uploads crashes as artifacts
- [ ] #6 docs/fuzzing.md explains how to run the fuzzers locally
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. fuzz/ crate (own workspace): target bodies in fuzz/src/lib.rs, one fuzz_targets/ binary each; the desktop's link modules compiled in by #[path]
2. teams-cli `fuzzing` feature: cfg-gated `fuzzing` hook modules (calendar.rs, turn.rs) for private parsers; public entry points everywhere else, so files owned by other batches stay untouched
3. Seeds: unit-test literals and json! values (fuzz/seeds_from_tests.py) plus packets from the test builders (fuzz/tests/write_seeds.rs)
4. fuzz/run.sh (fork mode, keeps going after findings) and .github/workflows/fuzz.yml (weekly + workflow_dispatch, 4 shards)
5. 35-minute run of every target on hosted runners; minimize and triage findings; fix those in unowned files with unit tests, report the rest for routing
6. docs/fuzzing.md
<!-- SECTION:PLAN:END -->
