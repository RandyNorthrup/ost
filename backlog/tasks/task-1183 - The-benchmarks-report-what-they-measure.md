---
id: TASK-1183
title: The benchmarks report what they measure
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T02:59:00Z'
updated_date: '2026-12-26T06:09:00Z'
labels:
  - performance
  - rust
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Four Codex findings on the benchmark examples are still true on main (GitHub issues #737, #738, #739, #755), and TASK-0862's measurements would run on these tools: wrong figures there would cost twice. Benchmark examples only; the app's paths do the same work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 #755 camera_replay: the phase times (denoise, input, wait, effects) are gathered for every frame; only the mask age and the model per mask stay behind mask_age
- [x] #2 #738 camera_bench: the bitrate is the first argument that is a number (kbps), wherever it stands, or --kbps; an unreadable one is an error, not 1500
- [x] #3 #739 receive_bench: each published picture is tied to its own access unit (a running number carried through in the picture), not FIFO; pictures never published are counted and printed
- [x] #4 #737: the segmentation worker keeps its inference times apart from the newest mask (when asked to), and camera_replay reads those
- [x] #5 The pure parts (argument reading, matching, summing) are functions with small tests, each red-drilled; the examples build with their features
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1018): teams_cli::bench (bitrate reading, picture numbers, matching) and ost_vfx::replay (the replay's figures), the worker's opt-in inference times, the three examples on them. Box linuxlt: clippy teams-cli --all-targets with audio,video,screencast and ost-vfx --all-targets green; cargo build --examples (teams-cli audio,video; ost-vfx) green; tests bench:: 10 passed, replay:: and the two kept-times tests 5 passed. Drills, each red at its own assert: d738 (the third argument again) bench_tests.rs:16 Ok(1500) vs Ok(600); d739 (FIFO again) bench_tests.rs:112 'its own, not 1's' Some(100) vs Some(300); d737 (the worker keeps nothing) cover_tests.rs:693 0 vs 29; d755 (steps only with a mask) replay_tests.rs:25 [] vs [3.0, 3.0]. (Clippy with audio,video and no screencast fails on main's SHARE_PREVIEW_TURN, webrtc_video.rs:1898, dead without screencast: not this task's; CI's feature set has screencast.)
Review fix (coordinator on #1018): the kept-times test waits for the kept times to match the masks made and stay so for 50 ms (at most 10 s), instead of a fixed 200 ms sleep (no new time bound; TASK-1182).

Codex on #1018 (two threads): a picture published with an unreadable number isn't also counted as never published (Pending::published_unread; test a_picture_published_unread_isnt_counted_as_never_published); camera_replay takes the masks finishing after the last frame (--fast, or a model still loading: Processor::model_starting, test the_model_is_starting_only_from_its_worker_to_its_load). Box linuxlt: clippy teams-cli (audio,video,screencast) and ost-vfx green, examples build, tests 11 + 6 passed; drills red at their own asserts: subtraction out, bench_tests.rs:165 2 vs 1; model_starting always false, cover_tests.rs:758 'its model is loading'.

Last round (coordinator, Codex on #1018): replay::last_times (the quiet time starts again while the model is starting; 1 s); bench::stamp_fits (288x16 up; receive_bench stops naming the size it got and the smallest); nothing measured never reads as a good number: bench::spread/latency_text ('no latency measured'), replay::frames_behind ('no frame used a mask'), camera_bench 'nothing measured' instead of a panic, no fingerprint without frames, an input with no pictures stops both examples. Box linuxlt at 6d3e755ae: clippy teams-cli (audio,video,screencast) and ost-vfx green, examples build, tests 14 + 10 passed; drills red at their own asserts: quiet reset out, replay_tests.rs:82 [] vs [120ms]; 0 ms for nothing, bench_tests.rs:182; Some(0.0) for no mask, replay_tests.rs:112; stamp_fits off by one, bench_tests.rs:173.

Codex on #1018 (lap): receive_bench's loop holds at least 300 pictures or the run (bench::loop_copies), Pending::pushed retires what waited a whole loop (at most one access unit per number waits), retirements no unread picture explains are counted (unseen_for_a_loop) and said, published pictures matching nothing are counted (unmatched) and said; CPU not measured instead of 0 %, latency µs saturated, --secs 0 stops. GitHub at cc895afdb: clippy 51904184198 green, example receive_bench 51904380326 green, base bench:: 51904413538 18/0; drill groups (drill-group judge, both COUNT): g1 51904456814 (loop: bench_tests.rs:266 Ok(1) vs Ok(300); retire: :209 Some("first") vs Some("second"), :223, :126, :238; unmatched: :141 0 vs 2), g2 51904484725 (explain: :211 'its unread picture explains it' 1 vs 0).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The benchmark examples report what they measure (#1018; closes #737, #738, #739, #755).

- camera_bench (#738): the bitrate is the one argument that's neither the clip, an MJPEG stream, an option nor its value, wherever it stands, or --kbps; one that can't be read, or two, stops the run instead of measuring 1500.
- receive_bench (#739): a clip's pictures carry their loop number (18 luma blocks along the top left), read back from each published picture, so each latency is its own access unit's; pictures passed over count as not published. An --h264 stream can't carry numbers: matched in order, and the run says so once a picture was dropped.
- camera_replay (#755, #737): each frame's steps are gathered with a mask or without; model per mask is every mask's time, kept by the worker while a benchmark asks (Processor::keep_inference_times).

The pure parts are teams_cli::bench and ost_vfx::replay with tests. Tests: bench:: 10, replay:: and the kept-times tests 5, all passing on linuxlt; clippy (teams-cli audio,video,screencast; ost-vfx) and the examples' builds green; drills d737, d738, d739, d755 each red at its own assert. The app does the same work: the worker takes one uncontended lock per mask and keeps nothing unless asked.
<!-- SECTION:FINAL_SUMMARY:END -->
