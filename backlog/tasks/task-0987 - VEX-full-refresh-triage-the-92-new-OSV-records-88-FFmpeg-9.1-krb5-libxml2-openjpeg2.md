---
id: TASK-0987
title: >-
  VEX: full refresh; triage the 92 new OSV records (88 FFmpeg 9.1, krb5,
  libxml2, openjpeg2)
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-22T12:00:00Z'
updated_date: '2026-12-27T05:47:00Z'
labels:
  - security
  - vex
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
docs/security/vex/ost.openvex.json's library part is the 2026-12-11 snapshot (TASK-0654). On 2026-12-22, build-vex.mjs on v0.6.1's bundled-libraries SBOM (QtWebEngine moved to 6.140.1, #871) found 92 OSV records triage.json has no decision for, all new since the snapshot: FFmpeg 9.1 88, krb5 2 (CVE-2026-131917, CVE-2026-155441), libxml2 1 (CVE-2026-156182), openjpeg2 1 (CVE-2026-147812). #871 regenerated only the QtWebEngine part, so these aren't in the VEX yet; a release's VEX (vex-release.mjs) says nothing about them. Order (coordinator): first the FFmpeg records a call or a recording can reach (decoders and demuxers for media other people send: H.264, AAC, Opus, VP8/VP9, AV1, MP4/MOV, WebM/Matroska, RTP/SRTP paths), since those play other people's data; tools/vex/ffmpeg-triage.mjs decides most from FFmpeg's fix commits and the build's sources. FFmpeg IDs: CVE-2026-73681 CVE-2026-141533 CVE-2026-150003 CVE-2026-150646 CVE-2026-151018 CVE-2026-151019 CVE-2026-151020 CVE-2026-151021 CVE-2026-151022 CVE-2026-151023 CVE-2026-151024 CVE-2026-151025 CVE-2026-151026 CVE-2026-151027 CVE-2026-151028 CVE-2026-151029 CVE-2026-151030 CVE-2026-151031 CVE-2026-151032 CVE-2026-151033 CVE-2026-151034 CVE-2026-151035 CVE-2026-151036 CVE-2026-151037 CVE-2026-151038 CVE-2026-151039 CVE-2026-151040 CVE-2026-151041 CVE-2026-151042 CVE-2026-151043 CVE-2026-151044 CVE-2026-151045 CVE-2026-154743 CVE-2026-154744 CVE-2026-154745 CVE-2026-154746 CVE-2026-154747 CVE-2026-154748 CVE-2026-154749 CVE-2026-154750 CVE-2026-154751 CVE-2026-154752 CVE-2026-154753 CVE-2026-154754 CVE-2026-154755 CVE-2026-154756 CVE-2026-154757 CVE-2026-154758 CVE-2026-154759 CVE-2026-154760 CVE-2026-154761 CVE-2026-154762 CVE-2026-154763 CVE-2026-154764 CVE-2026-154765 CVE-2026-154766 CVE-2026-154767 CVE-2026-154768 CVE-2026-154769 CVE-2026-154770 CVE-2026-155675 CVE-2026-156392 CVE-2026-156393 CVE-2026-156394 CVE-2026-156395 CVE-2026-156396 CVE-2026-156397 CVE-2026-156398 CVE-2026-156399 CVE-2026-156400 CVE-2026-156401 CVE-2026-156402 CVE-2026-156403 CVE-2026-156404 CVE-2026-156405 CVE-2026-156406 CVE-2026-156407 CVE-2026-156408 CVE-2026-156409 CVE-2026-156410 CVE-2026-156411 CVE-2026-156412 CVE-2026-156413 CVE-2026-156414 CVE-2026-156415 CVE-2026-156416 CVE-2026-156417 CVE-2026-156418
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 triage.json has a decision for each of the 92 records, FFmpeg's reachable-by-calls-and-recordings ones first, each with its evidence
- [ ] #2 ost.openvex.json is regenerated in full from a current release dry run's SBOM, with no record under investigation for lack of a decision, and node --test desktop/tests/vex.test.mjs passes
- [ ] #3 Any record found affected and reachable gets its own fix task (an FFmpeg or package update) and a note for the next release
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: triage.json has a decision for each of the 92 records, ost.openvex.json is made again from 0.6.9's published SBOM, for every bundled library but OpenSSL (2026-12-27: 1558 statements, 801 affected, 671 not affected, 85 fixed, 1 under investigation), desktop/packaging/vex-release.mjs fails when a release's VEX leaves out an affected or open record, and the README has the rule for a full refresh.

AC #1 (2026-12-26): 84 of the 88 FFmpeg records are decided by the build or the fix: 79 not built (74 by tools/vex/ffmpeg-triage.mjs, 5 by hand: ASF, setts, scale_vulkan, whisper twice) and 5 fixed in 9.1 (CVE-2026-141533, -154747, -154748, -154756, -154768, each with its commit). The other four are not_affected: CVE-2026-154770 (ffprobe), -150003 (swscale's colour mapping, never reached), -150646 (scaler parameters OST never sets) and -151045 (the movie filter, own recordings only). krb5's two are in kadmind, openjpeg2's in OpenJPIP, neither bundled; libxml2's needs a compiled pattern nothing in the AppImage makes. Evidence is in each reason. CVE-2026-155441 has a decision but no statement: Ubuntu withdrew its record on 2026-12-22.

Also decided, new since the task was written: openjpeg2 CVE-2026-157917 and -157918, apparmor CVE-2026-156668 and glib2.0 CVE-2026-113626, all not_affected.

The VEX files of 0.6.1 to 0.6.9 left out seven records on libopenjp2-7, libxslt1.1 and libxml2-16; checked in all nine releases' SBOM and VEX. Red drills on the new check: with the exit removed the test fails at 'a release with a missing statement fails' (0 !== 1) and v0.6.8's own files pass; with the library not compared it fails at the libxml2 CVE-3 comparison. With the check v0.6.8's own SBOM and VEX fail.

Settled after a second look (2026-12-26): CVE-2025-7425 is fixed. Ubuntu's changelog for the shipped libxml2 names it, the reproducer in libxslt's issue 140 is clean with the AppImage's own libxml2 and libxslt and writes to freed memory once the guard is taken out, and both files are byte for byte the same in all of 0.6.1 to 0.6.8 (0.6.9 lists the same package versions). libxml2 CVE-2026-137067, -137075 and -137082 and GLib's five records are not_affected: OST never runs the code (GIO is never loaded). So three of the seven left-out records affect OST, not four: OpenJPEG's CVE-2019-6988, CVE-2023-39328 and CVE-2023-39329.

gcc-16 has no package default any more: each of its five records has its own reason. CVE-2026-114691 (std::vector<bool>) is a header flaw; the reason says how the bundled C++ code was searched and what such a search can't find.

CVE-2026-150003 and CVE-2026-151045 hold only while the clip editor takes nothing but the person's own recordings: said in both reasons.

0.6.9 bundles the same 93 components as the dry run the decisions were checked on (52038841873 against 51918311773); its Flatpak has QtWebEngine 6.11.3 (the release run's log).

Criterion #3 so far: OpenJPEG's three records have a fix task of their own, filed with this change, and a changelog note.

Left: the bundled OpenSSL's records (libssl3t64) aren't in the file yet. #2 and #3 are ticked once it covers every bundled library.
<!-- SECTION:NOTES:END -->
