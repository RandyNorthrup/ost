---
id: TASK-1237
title: Town hall streams and recap audio play when a proxy is set
status: To Do
assignee: []
created_date: '2026-12-27T01:01:00Z'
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
- [ ] #2 The user's own exceptions and proxies stay as they are for every other address, for the web views too: no_proxy is only set when http_proxy is, and an upper-case NO_PROXY is carried over
- [ ] #3 It's set before any thread reads the environment
- [ ] #4 Red drill: without the change the test fails because the proxy was asked
<!-- AC:END -->
