---
id: TASK-0872
title: >-
  GPU decoder tests find their test streams without the build machine's source
  path
status: Done
assignee:
  - '@claude'
created_date: '2026-12-17T14:19:00Z'
updated_date: '2026-12-27T14:45:00Z'
labels:
  - calls
  - testing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The VA-API H.264 decoder tests (src/calling/vaapi_h264_dec_tests.rs, #659) read their streams with std::fs::read of env!("CARGO_MANIFEST_DIR")/src/calling/testdata, a path fixed when they are compiled. A release test executable built elsewhere (ghbuild tests-bin, in CI's container at /__w/ost/ost) and run on a GPU box therefore panics in every stream test. For #659's GPU run on linuxlt on 2026-12-17 the call bar agent made /__w/ost/ost/src/calling/testdata with sudo for the run and removed it after; no test run should need a root-owned directory.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The stream tests find their streams without the build machine's path: built into the test executable (include_bytes!) or from an environment variable (e.g. OST_TESTDATA), with the source tree as the default
- [x] #2 A tests-bin executable copied to another machine runs the GPU decode tests from any directory, without root
- [x] #3 docs/testing (or the test file) says how a hardware run finds its streams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The streams into the test executable (include_bytes!). 2. A way to ask for the GPU, so a run on a GPU box can't pass by skipping. 3. How to run them, in docs/testing. 4. A run on a machine with a GPU.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): not built: vaapi_h264_dec_tests.rs:116 still builds the stream path from env!("CARGO_MANIFEST_DIR"); no include_bytes! or OST_TESTDATA, nothing in docs. #2 live once built: a tests-bin copied to linuxlt run from /tmp as a plain user, about 15 min.

#1: the six streams are built into the test executable (fixture() in src/calling/vaapi_h264_dec_tests.rs, with include_bytes!), as the JPEG tests' pictures were. #3: docs/testing/gpu-tests.md.

With OST_GPU_TESTS=1 a VA-API test that finds no device, or no codec it needs on it, fails instead of skipping (src/calling/vaapi_gpu_tests.rs), so a run meant for a GPU can't pass by skipping. our_gpu_encoders_stream_is_bit_exact opens the GPU's encoder itself now; before it also needed OST_VAAPI_ENCODE=1, and skipped without it.

Run in a container without a GPU on 2026-12-27: the library's 4,737 tests passed. The test executable alone, copied to /tmp and run there as "nobody" with src/calling/testdata moved away: 108 of 108 VA-API and call title tests passed. The same with OST_GPU_TESTS=1: the 17 tests that need a GPU failed, and no other. Drills: the streams read from the source tree again: all 32 tests that read one without a GPU failed, at that read (the other 8 open the GPU first, and skip); a missing device that doesn't fail: asked_for_the_gpu_a_missing_device_fails failed.

Built so far: the streams in the executable, OST_GPU_TESTS and the how-to.
Open: #2, the copied executable's run on a machine with a GPU.

#2, run on a GPU, 2026-12-27 12:06 UTC: the test executable built on another machine, copied to linuxlt (Intel UHD, CometLake, iHD 26.1.2) and run as a plain user from an empty directory with OST_GPU_TESTS=1: 93 passed, 3 failed; every decode test of a stored stream is among the 93. With OST_VAAPI=0 on the same machine 17 failed, so the other 14 had used the GPU.
The three are the ones that need the GPU's encoder (the_encoder_keeps_its_bitrate_within_its_level, the_gpu_encodes_what_openh264_decodes, our_gpu_encoders_stream_is_bit_exact). Their messages weren't kept; vainfo -a there (14:45 UTC) shows H.264 encoding with VA_RC_CQP only and no VA_RC_CBR, which Encoder::new needs, so there is no encoder to test on that chip. docs/testing/gpu-tests.md says so and names them.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The VA-API tests' streams are built into the test executable, so it runs on any machine from any directory without root. OST_GPU_TESTS=1 asks for the GPU: a missing device or codec fails the test instead of skipping it. docs/testing/gpu-tests.md says how to run them, and which three need an encoder with a constant bitrate.

Run on linuxlt's Intel GPU: all decode tests pass; the three encoder tests can't run on that chip.
<!-- SECTION:FINAL_SUMMARY:END -->
