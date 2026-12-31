---
id: TASK-1237
title: Town hall streams and recap audio play when a proxy is set
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T01:01:00Z'
updated_date: '2026-12-31T18:08:00Z'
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
- [x] #1 With http_proxy set, the player reads OST's server on 127.0.0.1 itself: a test plays from it through FFmpeg with a stand-in proxy set, which gets no request
- [x] #2 The user's own exceptions and proxies stay as they are for every other address, for the web views too: no_proxy is only set when http_proxy is, and an upper-case NO_PROXY is carried over
- [x] #3 It's set before any thread reads the environment
- [x] #4 Red drill: without the change the test fails because the proxy was asked
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. main names 127.0.0.1 in OST's own no_proxy, first thing and only when http_proxy is set, the user's exceptions kept (desktop/src/player_proxy.rs).
2. A test plays from 127.0.0.1 through FFmpeg in a process of its own with a stand-in proxy set, first from a stand-in server, then from OST's own (StreamProxy).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: a_loopback_address_is_read_without_the_proxy (desktop/src/video_effects.rs) plays a town hall's stream, a playlist and its MPEG-TS segment, from StreamProxy, OST's own server on 127.0.0.1 (src/calling/live_stream.rs), through FFmpeg in a process of its own, with http_proxy naming a stand-in proxy: the proxy gets no request. Then the same without the list main sets: the stand-in is asked and nothing plays, so it is a proxy FFmpeg would have used. Microsoft's side of the server is a test's mock services.

Cloud run 2026-12-31 on 4a52832e01: 7,318 tests passed, 0 failed, the changed test ten times more; both clippy runs clean. Drills: with the list never set it is red at "the proxy was asked: [GET http://127.0.0.1:41297/.../0.m3u8]"; with the server answering 404 the player's process is red at "it opens".

Not in the test: Qt's own player (the test's is OST's, src/vfxplayer.cpp; both read through the same FFmpeg protocol code and the process's environment) and a recap's audio, which comes from the same server with the site's token added. The FFmpeg libraries of the AppImage played an HLS stream from 127.0.0.1 with the list this sets (2026-12-27). No look at the running app with a proxy set was made.

AC #2: this_device_is_added_to_the_users_exceptions, an_upper_case_list_is_carried_over and the_environment_is_left_alone_otherwise (desktop/src/player_proxy.rs). That Chromium takes a lone no_proxy as "no proxy at all" is from its source, not from a run.

AC #3: it_is_set_before_any_thread: main sets it before its first other step.

AC #4, cloud run 2026-12-27 on 445c4292f, when the test played a picture from a stand-in server: with the list never set the playback test is red at "the proxy was asked: [GET http://127.0.0.1:36487/picture]"; without the upper-case list, without the http_proxy condition and without the call in main, each one's own test is red and no other.

Same run: 6,154 tests passed, 0 failed, and again with a proxy in the environment, which was asked 0 times; both clippy runs clean.

Built so far (#1107): main names 127.0.0.1 in OST's own no_proxy when http_proxy is set, before any thread starts and with the user's exceptions kept, so the player reads OST's own server without the proxy. The test that reads OST's own server came later.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
With http_proxy set, the player asked the proxy for OST's own server on 127.0.0.1, and town hall streams and recap audio didn't play. main now names 127.0.0.1 in OST's own no_proxy before any thread starts, only when http_proxy is set and with the user's exceptions kept.

A test plays a town hall's stream from OST's own server through FFmpeg with a stand-in proxy set, which gets no request; without the change the proxy is asked.
<!-- SECTION:FINAL_SUMMARY:END -->
