---
id: TASK-0655
title: Bundle a patched, minimal FFmpeg in the AppImage
status: To Do
assignee: []
created_date: '2026-12-09T15:02:00Z'
updated_date: '2026-12-09T15:10:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the VEX triage (TASK-0653, docs/security/vex/ost.openvex.json). The AppImage, the tarball and AUR ost-bin bundle Ubuntu 26.04's FFmpeg 8.0.1-3ubuntu2. OSV.dev lists 247 vulnerabilities for it; 135 affect OST: demuxers, decoders and hardware decoding paths it reaches when it plays a video clip someone sent (Qt Multimedia probes the format from the content). Ubuntu ships fixes for some only in Ubuntu Pro (ESM Apps, 7:8.0.1-3ubuntu2+esm1..esm5), which the release doesn't build from, and most have no Ubuntu fix. Fix: build FFmpeg from the latest upstream point release in build-appimage.sh, configured with only the protocols, demuxers, decoders, encoders, muxers and filters OST uses (file, http(s), tls; mp4/mov, matroska/webm, mp3, aac, ogg, wav, hls, dash; h264, hevc, vp8, vp9, av1, aac, mp3, opus, vorbis, flac, pcm; libx264 and aac encoders; the mp4 muxer; the filters in src/api/video_clips.rs edit_graph). That also removes libass, librist (mbedtls, cJSON), libsrt, libbluray, libdvdnav, libgme, libopenmpt, libzvbi and the other external libraries only FFmpeg pulls in. Then refresh the VEX.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 build-appimage.sh bundles an FFmpeg built from a pinned, checksummed upstream release with a minimal configure
- [ ] #2 Video clips, live events, recap audio, ringtones and the clip editor still play and render (live check)
- [ ] #3 docs/security/vex/ost.openvex.json is refreshed: the removed components' statements go, the remaining FFmpeg CVEs are re-triaged
<!-- AC:END -->
