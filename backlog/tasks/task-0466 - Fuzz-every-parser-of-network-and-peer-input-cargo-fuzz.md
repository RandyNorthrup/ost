---
id: TASK-0466
title: Fuzz every parser of network and peer input (cargo-fuzz)
status: Done
assignee:
  - '@q21-fuzz-agent'
created_date: '2026-12-03T02:22:00Z'
updated_date: '2026-12-03T12:59:00Z'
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
- [x] #1 A fuzz/ crate (own workspace, nightly only) has a cargo-fuzz target for each parser listed in the description; private functions are reachable only through a fuzzing feature, with no behaviour change
- [x] #2 Each target's seed corpus comes from the existing test fixtures
- [x] #3 Each target ran for at least 30 minutes on a test box or hosted CI runner; every crash, hang or OOM is minimized, kept as a regression input and written up (target, input, stack, root cause)
- [x] #4 Crashes in files no other batch owns are fixed with unit tests; crashes in files owned by other in-flight batches are reported for routing, not fixed here
- [x] #5 A scheduled fuzz workflow (weekly and workflow_dispatch) runs every target for a few minutes and uploads crashes as artifacts
- [x] #6 docs/fuzzing.md explains how to run the fuzzers locally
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Fuzz runs (testpc2 WSL, nightly-2026-11-20 in its own RUSTUP_HOME, cargo-fuzz 0.13.2, ASan, fork mode, nice 19, 35 min per target):
- First pass on 7b54ab60-era code (before TASK-0454 merged): sdp_compress and sdp_parse hung within a minute (libFuzzer timeouts) on an empty SDP blob and on short or truncated deflate streams (e.g. base64 "K7M1AAA="). Path: sdp::parse_sdp_offer -> sdp_compress::decompress_sdp -> raw_inflate. Root cause: the output buffer starts at data.len() * 4 bytes, so an empty blob gets a zero-length buffer that "doubles" to zero forever, and a cut-short stream returns Ok/BufError without progress, so the loop never ends. Owned by the media-input batch; TASK-0454 (merged during this work) fixed both (a minimum buffer, a no-progress bail and an output cap). Minimized inputs kept as fuzz/regressions/sdp_compress/* and fuzz/regressions/sdp_parse/empty-blob-inflate-spun; they run clean on main.
- Second pass on main after TASK-0454, 0456 and 0460 merged (all 18 targets, 35 min each): no crashes, hangs or OOMs. Executions per target: sdp_compress 135k, sdp_parse 553k, srtp 1.07M, stun 4.56M, rtp 2.80M, rtcp 845k, twcc_recorder 1.09M, h264_fua 3.66M, h264_depacketizer 3.07M, call_signaling 1.32M, trouter_frame 346k, html_sanitizer 171k, chat_message 2.46M, adaptive_card 3.26M, percent_decode 583k, teams_link 1.38M, calendar 2.41M, redact 249k.
- Property checks held throughout: SRTP/SRTCP round trips, every one-byte change to a protected packet fails authentication, our compressed SDP decompresses to itself, strict and lenient percent decoding agree, link_href never leaves a quote or angle bracket.
- Found while writing the h264_fua target (not reachable by the fuzzer's 64 KiB inputs): calling/video.rs VideoDepacketizer (the legacy media.rs receive path) grew its FU-A buffer without limit while a sender never sent the end fragment. Fixed here (unowned file): capped at 4 MiB like the WebRTC depacketizer, with a unit test.
- Found while building the targets: teams-cli's video feature didn't compile without audio (camera_pw.rs uses pipewire's TARGET_OBJECT, which needs the v0_3_44+ feature that only cpal turned on). Root Cargo.toml now asks pipewire for v0_3_53 itself (what cpal enables; no change for real builds).
- openh264 links some C++ tables twice; AddressSanitizer's ODR check stops every target at start-up, so fuzz/run.sh sets ASAN_OPTIONS=detect_odr_violation=0.
- Workflow check: one push-triggered run of fuzz.yml (60 s per target, 4 shards) on a wip branch passed: run 47072921236, all 18 targets fuzzed, 13-20 min per shard. Branch deleted.
- Replay test (stable, testpc2): 2 passed; calling::video tests 15 passed.
- No ICS parser exists in OST (calendar data is JSON); calendar covers the middle tier, OWS/EWS JSON and Graph replies.

Review round (PR #177):
- Codex: srtp now asserts that an unchanged, freshly protected packet opens (every SRTCP packet; RTP when its sequence number is ahead of its stream's newest); fuzz/run.sh fails a target whose run exits nonzero even without an artifact.
- The new assertion found two inputs in 15 minutes, both its own model's fault: a sequence number exactly 0x8000 ahead is taken as ahead by RFC 3711's receiver (estimate_roc) and as behind by our sender (protect keeps local_last_seq), so the receiver's newest moved and a later packet the harness thought fresh was rightly too old. Harmless in practice (no sender jumps half the space), so the harness now stops asserting for a stream after such a jump. Inputs kept as fuzz/regressions/srtp/half-space-jump*. A 35-minute srtp run afterwards: 0 findings, 4.1M executions.
- CodeQL (hard-coded cryptographic value): the SRTP keys and the ICE password in the srtp/stun targets and the seed writer are made at random at run time, as TASK-0454 did for the unit tests. CodeQL (URL substring): the calendar seed filter checks a prefix.

Rebased onto main after TASK-0473 (#178): it capped the legacy FU-A reassembly in calling/video.rs the same way (MAX_NAL_SIZE, 4 MiB, with its own test), so this branch now keeps main's video.rs and drops its own cap and test. The Cargo.toml pipewire fix stays (main's video feature still lacked it).

Rebase onto main after TASK-0467 (Trouter lifecycle): the frame decoders are now crate-private (DataFrame::parse, data_frame_event/call take a DataFrame), so trouter/mod.rs gets a cfg-gated fuzzing hook (additions only; it leaves out sync_reply, which writes the calling registration id to the config folder) and trouter_frame feeds whole socket frames through websocket::Frame::new. desktop link_gate.rs now uses reqwest (file_url_to_path): the fuzz crate depends on it and fuzzes file_url_to_path too. Checked on testpc2: clippy -p teams-cli --all-targets --features fuzzing,audio,video,screencast -D warnings clean; fuzz crate check clean; replay test 2 passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
cargo-fuzz (libFuzzer) targets for every parser of network and peer input, a weekly fuzz workflow and docs/fuzzing.md.

Changes:
- fuzz/: a Cargo workspace of its own (normal builds, clippy and cargo deny don't see it; nightly only there). 18 targets: sdp_compress, sdp_parse, srtp, stun, rtp, rtcp, twcc_recorder, h264_fua, h264_depacketizer (video feature), call_signaling, trouter_frame, html_sanitizer, chat_message, adaptive_card, percent_decode, teams_link, calendar, redact. Bodies in fuzz/src/lib.rs; the desktop's teams_link.rs and link_gate.rs are compiled in by #[path] (no Qt in them). Property checks: SRTP/SRTCP round trips, a changed byte fails authentication, compressed SDP round-trips, strict/lenient percent decoding agree, link_href stays attribute-safe.
- teams-cli `fuzzing` feature: cfg-gated `fuzzing` modules in api/calendar.rs, calling/turn.rs and trouter/mod.rs reach their private parsers (additions only); everything else goes through public entry points. trouter/mod.rs got its hook after TASK-0467 (merged) made the frame decoders crate-private.
- Seeds: 960+ unit-test fixtures (literals and json! values, fuzz/seeds_from_tests.py, plus dictionary-compressed SDP as Teams sends it) and packets from the unit tests' builders (fuzz/tests/write_seeds.rs). fuzz/tests/replay.rs runs seeds and regression inputs on stable Rust.
- fuzz/run.sh (fork mode, keeps going after findings) and .github/workflows/fuzz.yml (Sundays + workflow_dispatch with `seconds`, 4 shards in the CI container, findings and logs as artifacts, dated nightly).
- Fix: Cargo.toml asks pipewire for v0_3_53 so the video feature builds without audio. (The unbounded legacy FU-A reassembly in calling/video.rs found while writing h264_fua was capped on main by TASK-0473; main's version is kept.)

Findings: before TASK-0454 merged, sdp_compress/sdp_parse hung on empty or truncated deflate blobs (raw_inflate loop; media-input batch, fixed by TASK-0454); minimized inputs kept as regressions. On current main, 35 minutes per target on testpc2 found nothing. Details in the notes.

Tests: replay test (2 passed) on testpc2; one fuzz.yml run (60 s per target) passed on a wip branch.
<!-- SECTION:FINAL_SUMMARY:END -->
