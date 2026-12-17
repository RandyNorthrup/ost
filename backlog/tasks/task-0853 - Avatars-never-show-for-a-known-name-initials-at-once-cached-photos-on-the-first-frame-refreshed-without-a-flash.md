---
id: TASK-0853
title: >-
  Avatars never show ? for a known name: initials at once, cached photos on the
  first frame, refreshed without a flash
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-17T01:44:00Z'
updated_date: '2026-12-17T02:02:00Z'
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
- [ ] #1 Teams 26304 is measured on a test PC at cold start and when opening a profile card: what shows before the photo (initials and their colour rule, or an empty person glyph) and how the photo replaces it
- [ ] #2 No avatar shows ? when the display name is known: initials show at once in Teams' colour rule; while the name isn't known OST shows what Teams shows for that state and looks the name up
- [ ] #3 Downloaded avatars persist in a small disk cache keyed by user id plus the photo's etag or version; after a restart the cached photo shows on the first frame and is refreshed in the background, swapping without a placeholder flash
- [ ] #4 Avatars for the visible chat list and the open chat are prefetched at startup
- [ ] #5 Every place that can draw ? (the shared avatar, profile card, chat list, people pane, call stage and the callers passing name || ?) is covered
- [ ] #6 A QML test covers: no ? with a known name, and a cached photo shown on the first frame
- [ ] #7 Time to first avatar at cold start and on opening a profile card is measured before and after, beside Teams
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
