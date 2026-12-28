---
id: TASK-1328
title: >-
  Calls: leaving a call you answered stops your microphone, camera and screen
  first
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-28T08:37:00Z'
updated_date: '2026-12-28T09:35:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call you answered was left with its sign-in loaded first and its media stopped after that. When the calling sign-in had to be renewed at that moment, the renewal went over the network, and your microphone, camera and shared screen went on until its answer came. A call you placed, and a meeting you joined, always stopped their media first.

0.6.12 has the fix for released versions; this is main's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Leaving an answered call stops our microphone, camera and screen before anything is waited for, the renewal of the sign-in included, for both kinds of call media
- [x] #2 Every way an answered call is left does so: the window's hang-up, a call left while it was being answered, one that was replaced, merged or handed over, and a held call that is left
- [x] #3 The desktop can't hang up an answered call with a sign-in it loaded before: the engine keeps those two functions to itself
- [x] #4 A test for each kind of media, with the renewal held back by the server, is red when the sign-in is loaded first
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ActiveCall::leave (src/calling/incoming.rs) stops both kinds of call media, then loads the call's own sign-in and ends the call. A WebRTC session goes as a whole: microphone, camera and screen. The desktop leaves through it everywhere: the window's hang-up, a call withdrawn while it was being answered, and leave_calls (desktop/src/backend.rs) for a call that was replaced, merged or handed over and for a held one. leave_calls ends a placed and an answered call side by side, so neither one's media waits for the other's hang-up. The two hang_up functions that take a sign-in are pub(crate), so the desktop can't load one first: it wouldn't compile.

Tests: leaving_an_sdes_call_stops_its_media_before_the_sign_in_is_renewed and leaving_a_webrtc_call_stops_its_microphone_before_the_sign_in_is_renewed. The calling token has lapsed and the server holds its renewal back; by then the media is gone (the SDES call's socket is free again, the WebRTC call's microphone is no longer read), no hang-up has gone out, and the one that follows carries the new token.

Checked on 2026-12-28 at b4da532081 on a cloud machine: engine 5224, desktop 1778 and the filters' 156 tests passed, the audio-only line 201, both clippys clean. With the sign-in loaded first, those two tests and no other fail, both at "our media still ran while the sign-in was renewed".

The camera and the screen have no test of their own here. Not seen live: it takes a call left in the moment the token lapses.
<!-- SECTION:NOTES:END -->
