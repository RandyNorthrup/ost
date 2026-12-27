---
id: TASK-1189
title: teams-cli builds clean with video and without screencast
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T04:07:00Z'
updated_date: '2026-12-26T16:56:00Z'
labels:
  - rust
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found on #1018's box run (TASK-1183): cargo clippy -p teams-cli --all-targets --features audio,video -- -D warnings fails on main because SHARE_PREVIEW_TURN (src/calling/webrtc_video.rs:1898) is used only with screencast. No release or CI build uses that combination (CI and the desktop add screencast), so it's low; a feature set that doesn't build hides other warnings when someone tries it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 SHARE_PREVIEW_TURN (and anything else only screencast uses) is behind the screencast feature, so clippy -D warnings passes for teams-cli with audio,video and with audio,video,screencast
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Put SHARE_PREVIEW_TURN behind the screencast feature, the same gate as its two uses; clippy -D warnings for teams-cli with audio,video and with audio,video,screencast on a build box.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1 (#1065, 85d36e24a): SHARE_PREVIEW_TURN in src/calling/webrtc_video.rs is under #[cfg(feature = "screencast")]; nothing else in teams-cli is screencast-only and unguarded: clippy found only that static. Evidence: on macmini at the change, cargo clippy -p teams-cli --all-targets --features audio,video -- -D warnings and the same with audio,video,screencast, both clean (0 warnings); #1065's CI green; Codex found nothing.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
teams-cli builds clean with audio,video and no screencast: the one screencast-only static (SHARE_PREVIEW_TURN) is gated like its uses (#1065). clippy -D warnings checked on a build box for both feature sets; no release or CI build changes.
<!-- SECTION:FINAL_SUMMARY:END -->
