---
id: TASK-1232
title: Voice isolation builds without dead code when video is off
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-27T00:08:00Z'
updated_date: '2026-12-27T00:49:00Z'
labels:
  - ci
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
cargo clippy -p teams-cli --all-targets --features audio -- -D warnings (the standalone CLI's audio-only build) failed on voice isolation's model download helpers, MODEL_MAX_BYTES and Profile::embedding: without video there is no model to fetch and no embedding to make. Four more dead-code warnings in that build are in webrtc_audio.rs and its tests (ADDED_SHARE_MID, REOFFER_TOKENS, added_share_line, Rx::no_audio) and are not part of this task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a build with audio and without video, voice_isolation.rs gives clippy nothing to report; with video nothing changes
- [x] #2 Shown on a box: the audio-only clippy names voice_isolation.rs without the change and not with it; the audio-only voice isolation tests pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Put the helpers only the video build uses (the model download, MODEL_MAX_BYTES, Profile::embedding) behind cfg(feature = "video"), the download helpers also behind test so their tests run in every build; then show the audio-only clippy before and after on a box.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence: the Mac mini's VM (2026-12-27, tree = main 07b85002e + this commit + an unrelated decoder commit): cargo clippy -p teams-cli --all-targets --features audio -- -D warnings names voice_isolation.rs 7 times without the change and 0 times with it; cargo test -p teams-cli --lib --features audio voice_isolation: 8 passed. The audio-only clippy still exits 101 on the four webrtc_audio warnings named in the description (not this task's). With video the change compiles nothing differently (cfg(feature = "video") only adds back what the video build had).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In a build with audio and without video, voice isolation no longer leaves dead code for clippy: the model download and the profile embedding are built only with video. Shown on the Mac mini: the audio-only clippy named voice_isolation.rs 7 times before and 0 after; the audio-only voice isolation tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
