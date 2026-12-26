---
id: TASK-1181
title: The picture cache tests count the work instead of timing it
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T01:28:00Z'
updated_date: '2026-12-26T05:36:00Z'
labels:
  - tests
  - desktop
dependencies:
  - TASK-0919
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0919 bounded the picture cache sweep and forgetting by wall time (5,000 vs 500 at most 25 times, 10,000 vs 1,000 at most 30 times). Both bounds failed on busy runners after it was Done: main's Coverage run 51870826099 (forgetting, 40 times against 30) and #976's Build and test job 160381212687 (sweep, 27.6 times against 25), so they block PRs. The tests should show a lookup each and no scan, and a sweep linear in the cache, by counted work, with no clock.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The forgetting test counts the key set's hashes (swept_entries generic over its BuildHasher): one per swept key and one per picture looked up, exact for 1,000 and 10,000 pictures
- [x] #2 The sweep test counts its file system calls (photo_fs, counted in tests only): one directory read, one look per file, five looks and five removals per removed picture, exact for 500 and 5,000; a source check that the sweep calls nothing in std::fs past photo_fs
- [x] #3 No change to what the product does or how fast: the counting is cfg(test) only
- [x] #4 Red drills: the old forgetting scan put back, and a sweep that lists the directory per removed picture, each fail by count
- [x] #5 The other wall-clock test bounds are listed in the notes with one word each (counted, generous or to change)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Other tests that bound wall time (read, not measured; 2026-12-26). Each gets one word: counted (counts work), generous (a hang guard far above the normal time), or to change (within about 3x of its bound, so a busy runner can break it). None of them has failed so far, so this PR changes only the two picture cache tests.
- to change: src/calling/webrtc_audio_tests.rs a_keyframe_leaves_the_forwarder_spread_not_as_one_burst (real UDP: first packet under 50 ms, spread 40-200 ms against about 64 ms); desktop/src/ka_sandbox.rs:1376 a_silent_sandbox_is_killed_at_the_deadline (about 5.2 s against 10 s); src/calling/turn_tests.rs:837 and :870 (refresh at about 3 s against 4 s, about 2 s against 3.2 s); src/api/client_net_tests.rs:797 background_work_waits_for_a_closed_gate_then_goes_on (1.25-3.0 s against 4 s); src/calling/rtx_tests.rs:180 nacks_for_numbers_never_sent_cost_a_few_steps_each (512k lookups against 1 s, a debug build; borderline).
- generous: desktop/src/main.rs:2257; desktop/src/ka_sandbox.rs:1058; src/svg.rs:263, :278; src/calling/webrtc_audio_rtx_tests.rs:330, :357; src/calling/audio.rs:1266; src/calling/incoming_net_tests.rs:238, :400; src/calling/outgoing_net_tests.rs:2991; src/calling/camera.rs:1295; src/calling/camera_more_tests.rs:60; src/calling/pw_defaults.rs:344; src/calling/vaapi_h264_dec_tests.rs:709; src/calling/relays_tests.rs:352 (only about 4 times); src/api/chat_net_tests.rs:2416; src/api/link_unfurl.rs:827; src/api/emoticons.rs:1769; src/api/messages.rs:8897; src/api/client_net_tests.rs:775, :802; src/api/client.rs:1986; src/api/drive_speed.rs:444; src/trouter/websocket.rs:550; src/api/meeting_wake_send_tests.rs:173; plus loop deadlines that only matter on failure (turn_tests, webrtc_audio_tests, relays_tests, meeting_media*, cameo/video_effects ws tests, mem_trim_tests).
- counted: the two picture cache tests here. Paused or simulated clocks (no runner effect): reoffer_pace, trouter/mod.rs, ka_sandbox_pipe_tests, packet_pacer.

Built so far (task-photo-cache-counts, 36af57644 on main 319ffc535): the forgetting counts its key set's hashes and the sweep its file system calls (photo_fs), exact. GitHub clippy run 51880873473 green; backend::tests run 51880873347 OK (22 passed, both new tests among them). Drills on linuxlt, each red at its own count: d1 (the old scan back) left 0, right 1700 at backend.rs:20038; d2 (the directory listed again per removed picture) left 347576, right 6501 at backend.rs:19956.

Merged in #1013 (2026-12-26 03:48 UTC). The six 'to change' tests have a task of their own (it names this one).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The picture cache tests count the work instead of timing it (#1013).

- The forgetting test counts the key set's hashes: swept_entries is generic over its BuildHasher, and a counting hasher in the test asserts one hash per swept key and one per picture looked up, exactly, for 1,000 and 10,000 pictures.
- The sweep test counts its file system calls through photo_fs, a module whose counters exist in tests only: one directory read, one look per file, five looks and five removals per removed picture, exactly, for 500 and 5,000 pictures; a source check keeps std::fs out of the sweep.
- The product does the same work: the counting is cfg(test) only.
- Red drills on linuxlt: the old forgetting scan put back (347,576 hashes against 6,501) and a sweep listing the directory per removed picture (1,700 reads against 1) each fail by count. GitHub: clippy and backend::tests (22 passed) green.
- The other wall-clock bounds are listed in the notes; the six to change have a task of their own.
<!-- SECTION:FINAL_SUMMARY:END -->
