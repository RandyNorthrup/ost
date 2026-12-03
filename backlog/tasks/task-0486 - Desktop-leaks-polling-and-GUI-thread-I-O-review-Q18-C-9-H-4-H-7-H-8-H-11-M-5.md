---
id: TASK-0486
title: >-
  Desktop leaks, polling and GUI-thread I/O (review Q18: C-9, H-4, H-7, H-8,
  H-11, M-5)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T11:36:00Z'
updated_date: '2026-12-03T13:59:00Z'
labels:
  - perf
  - review
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Perf review batch Q18 (perf-verified rows C-9 recap windows, H-4 GUI-thread I/O, H-7 work-location/HID/sign tick, H-8 per-notification D-Bus thread, H-11 link_unfurl/smart_replies/richtext, M-5 presenting queue and zombies, M-4 profile_card, H-2 Chromium flags).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Recap windows and audio recap players are destroyed on close
- [x] #2 One shared D-Bus listener handles ActionInvoked/NotificationClosed for every notification, mapped by id (unit test)
- [x] #3 work_location reuses one system-bus connection
- [x] #4 HID telephony poll slows down when no device is present
- [x] #5 Queued remote-control commands are dropped when no call is active (presenting.rs)
- [x] #6 xdg-open and other spawned children are reaped (unit test)
- [x] #7 Sign-detection tick stops when the call ends
- [x] #8 downloads_action gdbus, save_recording, add_upload, collect_support_files and ClipFrames::prepare mic open run off the GUI thread
- [x] #9 link_unfurl precompiles patterns and stops at the first installed match, results unchanged (unit test)
- [x] #10 smart_replies regex in OnceLock; richtext detectLanguage table static const
- [x] #11 profile_card runs independent requests concurrently (unit test)
- [x] #12 Chromium anti-throttling flags only when the video filter is in use
- [x] #13 Idle CPU 10 min before/after and thread/connection counts after 20 notifications measured on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check each verified row on current main (C-9 recap windows, H-8 notifications, H-7 work location/HID/sign tick, M-5 presenting queue/zombies, H-4 GUI-thread I/O, H-11 link_unfurl/smart_replies/richtext, M-4 profile_card, H-2 Chromium flags).
2. Fix each in place; unit tests for the notification mapping, child reaping, command queue, link matching (against the old regex form), profile_card concurrency, Chromium flag gating.
3. Baseline (origin/main) and new harness builds; idle CPU 10 min each on linuxlt, then 20 message notifications (OST_SYSTEM_NOTIFICATIONS=1) and thread/D-Bus connection counts.
4. PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main: the H-4 settings cache and the MtmaHub timer gating were already done (with_settings cache; MtmaHub timer runs only while shown), so they are not repeated here.
- Live (linuxlt, KDE Plasma 6.6, OST_SYSTEM_NOTIFICATIONS=1; baseline = a ghbuild harness binary of main from 2026-12-03 ~11:50 UTC, same profile as the new ghbuild binary):
  - 20 message notifications (OST Test 3 -> ost-test1): baseline threads 74 -> 114 and session-bus connections 5 -> 25; new build threads 74 -> 89, connections 5 -> 6 (the one shared connection).
  - Click: KDE InvokeAction(id, "default") on the new build's notification opened the chat (messages loaded, marked read) through the shared listener.
  - Idle CPU, side by side, signed out, offscreen, 10 min: baseline 0.91 s (0.15%), new 0.53 s (0.09%).
  - Signed in (sequential, ost-test1, 10 min): baseline 1.38%, new 3.84%, but the new run had 4 incoming calls and 65 chat pushes from other agents' tests on the shared account, so it is not comparable. A side-by-side on-screen run favoured whichever window was underneath (base 0.17%, new 0.78%, new window on top).

- Codex (PR #190): label_matches made bounded (DP) after a backtracking blow-up report; the clip recorder waits for ClipFrames.micOpening so the off-thread microphone open doesn't silence the clip's start.
- A second on-screen side-by-side run with the start order swapped gave main 0.16% vs branch 0.18%: the window on top costs more, whichever binary it is.
- Not done here (other batches): the extended-diagnostics log cap (Q12 with the log tail), team_roster/member_emails/libraries (TASK-0470), BLE scan guard (Q7), strings fetch (Q17), recording.rs dumps (Q10).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review batch Q18: desktop leaks, polling and GUI-thread I/O (perf C-9, H-2, H-4, H-7, H-8, H-11, M-4, M-5).

Changes:
- notify_bus.rs: desktop notifications go over one shared session-bus connection. One listener handles ActionInvoked/NotificationClosed and dispatches by notification id (capped table). notify-rust is removed.
- Recap windows and Audio recap players are destroyed on close; each player has its own reply tag.
- work_location keeps one system-bus connection and wakes on NetworkManager PrimaryConnection changes.
- The HID service idles at 1 s (recv_timeout) when no headset is open.
- Remote-control commands expire 10 s after they were made, not 10 s each; our input never waits for a call.
- spawn_reaped/open_with reap xdg-open and other children through tokio::process.
- The sign-detection ticker stops when the call ends.
- Moved off the GUI thread: the downloads reveal (zbus), save_recording, add background (async reply), support files and the ClipFrames microphone (micOpening; the recorder waits for it).
- link_unfurl matches labels with bounded DP, caches path regexes and stops at the first installed match. The smart_replies regex is built once; the richtext detectLanguage table is static.
- profile_card sends its four independent requests with tokio::join!.
- The Chromium anti-throttling flags are set only when a video filter is chosen.

Tests: notify_bus mapping and cap; child reaping; command-queue expiry; link match equivalence with the regex form, plus bounded time; profile_card concurrency (barrier); Chromium flag gating.

Live (linuxlt, KDE): after 20 notifications, main went from 5 to 25 bus connections and 74 to 114 threads; this branch went from 5 to 6 and 74 to 89. A KDE InvokeAction on a notification opened the chat. Idle CPU offscreen, signed out, side by side: 0.15% on main, 0.09% here. The signed-in on-screen runs were dominated by account activity and window stacking (details in the notes).
<!-- SECTION:FINAL_SUMMARY:END -->
