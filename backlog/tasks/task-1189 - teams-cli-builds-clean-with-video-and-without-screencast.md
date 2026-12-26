---
id: TASK-1189
title: teams-cli builds clean with video and without screencast
status: To Do
assignee: []
created_date: '2026-12-26T04:07:00Z'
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
- [ ] #1 SHARE_PREVIEW_TURN (and anything else only screencast uses) is behind the screencast feature, so clippy -D warnings passes for teams-cli with audio,video and with audio,video,screencast
<!-- AC:END -->
