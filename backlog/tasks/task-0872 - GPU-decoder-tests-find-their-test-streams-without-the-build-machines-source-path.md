---
id: TASK-0872
title: >-
  GPU decoder tests find their test streams without the build machine's source
  path
status: To Do
assignee: []
created_date: '2026-12-17T14:19:00Z'
updated_date: '2026-12-25T17:28:00Z'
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
- [ ] #1 The stream tests find their streams without the build machine's path: built into the test executable (include_bytes!) or from an environment variable (e.g. OST_TESTDATA), with the source tree as the default
- [ ] #2 A tests-bin executable copied to another machine runs the GPU decode tests from any directory, without root
- [ ] #3 docs/testing (or the test file) says how a hardware run finds its streams
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): not built: vaapi_h264_dec_tests.rs:116 still builds the stream path from env!("CARGO_MANIFEST_DIR"); no include_bytes! or OST_TESTDATA, nothing in docs. #2 live once built: a tests-bin copied to linuxlt run from /tmp as a plain user, about 15 min.
<!-- SECTION:NOTES:END -->
