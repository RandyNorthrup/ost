---
id: TASK-0596
title: >-
  Hand badge and raised-hand outline as Teams in Light and High contrast;
  speaking ring in the dark; ci_guard's negative qml_ready
status: Done
assignee:
  - '@claude-badge-parity'
created_date: '2026-12-08T19:21:00Z'
updated_date: '2026-12-08T20:12:00Z'
labels:
  - meetings
  - theme
  - ci
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0592 (PR #312), which matched dark meeting tiles to Teams and measured that Light and High contrast still differ: Teams' Light hand badge is #FAFAFA with a 1 px #D1D1D1 border, radius 20, count #252423, and its raised-hand outline 4 px #EAA300; in High contrast the badge is black with a white border and count, and the outline 4 px white. OST keeps main's earlier values (white badge with #EBEBEB, 3 px #EAA300 in both). The speaking outline's thin inner ring is #F5F5F5 outside High contrast and Teams' dark value was not measured. Separately, CI's startup guard (tools/perf/ci_guard.sh) failed once with 'PERF qml_ready -69' (run 48119993562 attempt 1), which the guard read as no qml_ready. Built so far: Theme.qml's handBadge, handBadgeBorder, handRaised and handRaisedWidth (TASK-0592) with dark values; the HC badge (#000000, #FFFFFF border, white count) already matches Teams.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' Light and High contrast hand badge and raised-hand outline re-measured on a Windows 11 test PC (read-only WebView2 debugging, debugging port removed and Teams' settings restored afterwards)
- [x] #2 Light and High contrast use Teams' values through Theme.qml's handBadge, handBadgeBorder, handRaised and handRaisedWidth (and the badge count colour); Dark unchanged from TASK-0592
- [x] #3 The speaking outline's inner ring measured in a dark Teams meeting with a test account talking (virtual mic), and OST fixed if it differs
- [x] #4 Live check in Light, High contrast and Dark with screenshots against Teams
- [x] #5 ci_guard: the cause of the negative qml_ready found and fixed, a negative time fails as a wrong origin rather than passing or reading as missing, a real slow startup still fails; tests in desktop/tests/ci_guard.test.mjs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. ci_guard: find why qml_ready went negative (CI log of run 48119993562 attempt 1), fix the time origin, make a negative time fail as a wrong origin, tests with a uutils-like fake date (red drill against main's guard).
2. Measure Teams desktop on testpc2 (OST Test 2) over read-only WebView2 debugging in Light, High contrast and Dark: hand badge, raised-hand outline, and the speaking outline with a test account speaking via a virtual-mic tone.
3. Theme.qml: Light/HC values in handBadge, handBadgeBorder, handRaised, handRaisedWidth (+ a count colour entry); speaking inner ring if it differs.
4. Live check on linuxlt or testpc1 (OST_QML_DIR with a main harness build), Light/HC/Dark, screenshots against Teams; restore Teams' theme and remove the debugging port.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- ci_guard cause: CI run 48119993562 attempt 1, run 2: PipeWire logged from the process at 17:46:49.651 while QML reported qml_ready -69 ms after t0; both sides are CLOCK_REALTIME (Qt's Date.now() is QDateTime::currentDateTimeUtc()). The origin was wrong: Ubuntu 26.04's date is uutils 0.10, whose %3N drops %N's leading zeros before taking three digits (testpc2 WSL Ubuntu 26.04: 48 of 400 %s%3N readings differed from %s.%N, e.g. 1796757591.010865630 -> ...108). A launch in the first tenth of a second was timed from up to ~1 s late (run 2 started at ~.07 s). Plain %N is right (300/300).
- ci_guard fix: epoch ms from %s%N less six digits (also ping.sh and teams_web.sh, which time the same way); negative times are read and fail as a wrong time origin; limits unchanged. Not changed: teams_web.sh and teams_desktop.sh's ISO 'ts' fields still use %3N (cosmetic: a record's timestamp, not a timing).
- Teams measured on testpc2 (Windows 11, Teams desktop, OST Test 2) over read-only WebView2 debugging (port 9635; registry value removed as soon as it listened; Teams restarted without it afterwards, port closed). Meet now with OST Test 3 (OST on linuxlt, speaking: a voice-like ffmpeg signal into a null-sink virtual mic ost_badge_mic, OST playback to a null sink, no camera: OST_CAMERA_DEVICE=/dev/video99 and a local harness patch forcing camera off) and OST Test Room (OST, muted, hand raised); Teams raised its hand too.
- Teams values, Light / Dark / High contrast: raised-hand outline ::before 4 px #EAA300 / #EFB839 / #FFFFFF, radius 6; speaking outline ::before 4 px #5B5FC7 / #7F85F5 / #1AEBFF, radius 6; both have an ::after (inset 4, radius 3) with a 1 px outline #F5F5F5 / #1F1F1F / #000000 (the call screen's colour) over the ring's inner pixel; hand badge 37.14 x 27, radius 20, padding 0 4 0 7, #FAFAFA + 1 px #D1D1D1 + count #252423 14/600 / #242424 + #666666 + #FFFFFF / #000000 + #FFFFFF + #FFFFFF.
- OST before: Light and HC badge/outline as main (white/#EBEBEB, 3 px #EAA300 in both); speaking outline #5B5FC7 in the dark (Teams #7F85F5) and #FFFFFF in HC (Teams #1AEBFF); its inner line #F5F5F5 in the dark (Teams #1F1F1F) and #FFFFFF in HC (Teams #000000), 0.67 px 4 px in (Teams 1 px 3 px in); no inner line on the raised-hand outline; badge 28 high (Teams 27).
- Fix: Theme handRaised HC #FFFFFF, handRaisedWidth 4, handBadge/handBadgeBorder Light #FAFAFA/#D1D1D1, new handBadgeText (#252423 / #FFFFFF / #FFFFFF); MeetingTile StreamOutline (4 px ring, 1 px callBackground line 3 px in, radius 4) for speaking (theme.brand) and the raised hand; badge 27 high. Dark's #312 values (stage, tiles, badge #242424/#666666, outline #EFB839) unchanged.
- Live check (linuxlt, harness build of this branch, OST_QML_DIR with the branch QML plus a local, uncommitted harness patch keeping the hand up and grabbing every 10 s): Light, Dark, HC grabs sampled: speaking 3 px brand + 1 px #F5F5F5/#1F1F1F/#000000; hand 4 px #EAA300/#EFB839/#FFFFFF; badge #FAFAFA/#242424/#000000 with antialiased #D1D1D1/#666666/#FFFFFF border, 27 px high. Teams screenshots in the same three modes.
- Seen, not changed: OST's raise-hand ranks disagreed with Teams' in two of three runs (OST Room 2 / Test 2 1 vs Teams 1 / 2, then OST Room 1 / Test 2 2 vs Teams Test 2 1 / Room 2). Needs its own task.
- Teams restored: theme Follow operating system theme, Always use dark theme for calls off (as found).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Meeting tiles' raised-hand badge and outline now match Teams desktop in Light and High contrast, and the speaking outline matches in the dark and High contrast; CI's startup guard no longer mis-times one launch in ten.

Teams (measured on testpc2 over read-only WebView2 debugging, Light / Dark / High contrast): raised-hand outline 4 px #EAA300 / #EFB839 / #FFFFFF; speaking outline 4 px #5B5FC7 / #7F85F5 / #1AEBFF; both with a 1 px #F5F5F5 / #1F1F1F / #000000 line over the ring's inner pixel; badge 27 high, #FAFAFA with #D1D1D1 and a #252423 count / #242424, #666666, #FFFFFF / #000000, #FFFFFF, #FFFFFF.

Changes:
- Theme.qml: handRaised #FFFFFF in High contrast, handRaisedWidth 4 everywhere, handBadge #FAFAFA and handBadgeBorder #D1D1D1 in Light, new handBadgeText.
- MeetingTile.qml: a StreamOutline component (4 px ring and the 1 px callBackground line 3 px in) for speaking, in theme.brand, and for the raised hand; badge 27 high with handBadgeText.
- Specs (call-and-meeting-window.md section 7, meeting-video.md gallery) record the measurements.
- tools/perf/ci_guard.sh (and ping.sh, teams_web.sh): epoch ms from %s%N, not %3N, which uutils' date (Ubuntu 26.04) gets wrong; a negative time fails as a wrong time origin. ci_guard.test.mjs covers it (three new cases fail against main's guard).

Live check: linuxlt, harness build of this branch, OST Test Room and OST Test 3 (speaking through a virtual mic) with Teams as OST Test 2; Light, Dark and High contrast grabs sampled against Teams' values and screenshots.

Not changed: OST's raise-hand ranks sometimes disagree with Teams' order (needs its own task).
<!-- SECTION:FINAL_SUMMARY:END -->
