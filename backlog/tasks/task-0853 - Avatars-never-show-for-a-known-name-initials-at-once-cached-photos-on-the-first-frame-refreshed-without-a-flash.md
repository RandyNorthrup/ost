---
id: TASK-0853
title: >-
  Avatars never show ? for a known name: initials at once, cached photos on the
  first frame, refreshed without a flash
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-17T01:44:00Z'
updated_date: '2026-12-18T15:15:00Z'
labels:
  - desktop
  - parity
  - performance
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy (2026-12-17): "when the app first loads or when you click into a user's profile it takes a bit to load and shows a question mark in the avatar box; it is jarring and that does not happen in Windows Teams". OST's Avatar draws "?" while its name is empty (Avatar.initials) and asks for no picture until a name is known; many callers pass name || "?"; the profile card names its avatar from the card once it loads (card.displayName). Pictures are cached on disk (user-<oid>-<name hash>.jpg, 24 h) but an avatar without a name can't find them, and a cached picture is decoded asynchronously and painted 50 ms after it is ready, so initials show first. TASK-0821 fixed the call stage's "?" for a call placed by id alone by looking up the person's name.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams 26304 is measured on a test PC at cold start and when opening a profile card: what shows before the photo (initials and their colour rule, or an empty person glyph) and how the photo replaces it
- [x] #2 No avatar shows ? when the display name is known: initials show at once in Teams' colour rule; while the name isn't known OST shows what Teams shows for that state and looks the name up
- [x] #3 Downloaded avatars persist in a small disk cache keyed by user id plus the photo's etag or version; after a restart the cached photo shows on the first frame and is refreshed in the background, swapping without a placeholder flash
- [x] #4 Avatars for the visible chat list and the open chat are prefetched at startup
- [x] #5 Every place that can draw ? (the shared avatar, profile card, chat list, people pane, call stage and the callers passing name || ?) is covered
- [x] #6 A QML test covers: no ? with a known name, and a cached photo shown on the first frame
- [x] #7 Time to first avatar at cold start and on opening a profile card is measured before and after, beside Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams 26304 (cold start, profile card; testpc2 window 2026-12-17 08:45) and OST before/after with --avatar-timing.
2. Avatar: never "?": a known name draws initials at once; none yet (or a caller's "?") draws Fluent's no-name person glyph and looks the name up (backend.personName, TASK-0821's lookup: the session's names, else the short profile). The picture is asked for by id alone too (the person's newest cached picture).
3. Cache: a picture's URL carries its file's version; refreshes ask with the kept ETag (If-None-Match) and leave an unchanged picture (304 or the same bytes) as it is; a person's or group chat's picture is kept as a round PNG (ost_round_picture) shown with a plain Image decoded at once: on the first frame, no initials between.
4. Prefetch from Rust: the chat list's first 40 rows when it first comes, a chat's senders as its messages come.
5. Profile card: the clicked avatar's name goes with it (rememberPersonName).
6. Tests: Rust (cache, ETag, prefetch choice), QML (no ?, first frame), box-tested.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-17 live (testpc1 WSL, OST Test 2, --avatar-timing, three runs each; Teams 26304 on testpc2 as OST Test 2, two cold launches): "?" shown, Teams never / before 1 per run / after 0; profile card first frame, Teams initials then the photo 79-114 ms later / before "?" then initials then the photo 1.5-2.1 s later / after the photo; chat list at start, Teams every photo on the list's first frame (6.4 s after launch) / before 0 photos on the first frame / after 5 on the first frame.
- Codex review fixes on #703: prefetches pass the chat-picture generation check; a caller's own picture stays; square person avatars draw the unrounded original; a name lookup tells every id alias; concurrent stores and round-picture writes each use their own temporary file; your own card is seeded with your name (Teams offers no way to open your own card from a "(You)" chat to compare: its search never suggests yourself).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Avatars never show "?" and show cached pictures on their first frame, as Teams 26304 does (#703).

Changes:
- Avatar.qml: a known name draws initials at once; no name yet (or a caller's "?") draws Fluent's no-name person glyph and looks the name up (knownPersonName at once, personName after the bindings settle). A person's or group chat's cached picture is a round PNG (ost_round_picture) shown with a plain Image: on the first frame on every renderer; square avatars draw the unrounded original.
- Picture cache: URLs carry the file's version; refreshes ask with the kept ETag (photo_versioned, If-None-Match) and leave an unchanged picture alone; every write uses its own temporary file.
- Prefetch (Rust): the chat list's first 40 rows as it first comes, an open chat's senders as its messages come; group chat pictures pass the generation check.
- Profile card: named on its first frame from what its opener knew (requestProfile(mri, name, presence)); your own card from your name.

Tests: tst_avatar_placeholder.qml, tst_profile_card_first_frame.qml (incl. markup in a seeded name shown as text), Rust cache/ETag/prefetch/name-alias/concurrent-store tests; box-tested with ghbuild clippy and harness-tests.

Live: "?" 1 per run before, 0 after; profile card photo on its first frame (before 1.5-2.1 s); Teams shows initials ~80-115 ms on its card first.
<!-- SECTION:FINAL_SUMMARY:END -->
