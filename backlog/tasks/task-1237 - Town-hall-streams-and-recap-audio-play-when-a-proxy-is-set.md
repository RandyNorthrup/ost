---
id: TASK-1237
title: Town hall streams and recap audio play when a proxy is set
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T01:01:00Z'
updated_date: '2026-12-27T03:59:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The player reads town hall streams and recap audio from OST's own server on 127.0.0.1 (src/calling/live_stream.rs). FFmpeg takes a proxy from the environment (http_proxy) for every address no_proxy doesn't name, loopback included, so with http_proxy set the proxy is asked for 127.0.0.1 and nothing plays. Measured 2026-12-27 with the FFmpeg 9.1 libraries of OST's AppImage and an HLS stream on 127.0.0.1: it plays with no proxy or with no_proxy=127.0.0.1; with http_proxy alone, or with NO_PROXY=127.0.0.1, no_proxy=localhost or no_proxy=127.0.0.0/8, the proxy got the request and nothing played.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With http_proxy set, the player reads OST's server on 127.0.0.1 itself: a test plays from it through FFmpeg with a stand-in proxy set, which gets no request
- [x] #2 The user's own exceptions and proxies stay as they are for every other address, for the web views too: no_proxy is only set when http_proxy is, and an upper-case NO_PROXY is carried over
- [x] #3 It's set before any thread reads the environment
- [x] #4 Red drill: without the change the test fails because the proxy was asked
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1, open: a_loopback_address_is_read_without_the_proxy (desktop/src/video_effects.rs) opens and plays a picture from 127.0.0.1 through FFmpeg in a process of its own, with http_proxy naming a stand-in proxy that gets no request. It reads from a stand-in server and through OST's own FFmpeg player, not from the town hall or recap server through Qt's. The FFmpeg libraries of the AppImage played an HLS stream from 127.0.0.1 with the list this sets (2026-12-27). Missing: OST started with http_proxy set, a recap's audio or a town hall played.

AC #2: this_device_is_added_to_the_users_exceptions, an_upper_case_list_is_carried_over and the_environment_is_left_alone_otherwise (desktop/src/player_proxy.rs). That Chromium takes a lone no_proxy as "no proxy at all" is from its source, not from a run.

AC #3: it_is_set_before_any_thread: main sets it before its first other step.

AC #4, cloud run 2026-12-27 on 445c4292f: with the list never set the playback test is red at "the proxy was asked: [GET http://127.0.0.1:36487/picture]"; without the upper-case list, without the http_proxy condition and without the call in main, each one's own test is red and no other.

Same run: 6,154 tests passed, 0 failed, and again with a proxy in the environment, which was asked 0 times; both clippy runs clean.

Built so far (#1107): main names 127.0.0.1 in OST's own no_proxy when http_proxy is set, before any thread starts and with the user's exceptions kept, so the player reads OST's own server without the proxy. Open: #1, the look in the running app with a proxy set.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
With http_proxy set, the player asked the proxy for OST's own server on 127.0.0.1, and town hall streams and recap audio didn't play. main now names 127.0.0.1 in OST's own no_proxy before any thread starts, only when http_proxy is set and with the user's exceptions kept.

Open: a look at the app itself with a proxy set (#1).
<!-- SECTION:FINAL_SUMMARY:END -->
