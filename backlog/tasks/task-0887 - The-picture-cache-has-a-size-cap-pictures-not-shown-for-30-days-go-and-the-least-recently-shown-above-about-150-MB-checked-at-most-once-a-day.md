---
id: TASK-0887
title: >-
  The picture cache has a size cap: pictures not shown for 30 days go, and the
  least recently shown above about 150 MB, checked at most once a day
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-18T19:36:00Z'
updated_date: '2026-12-19T03:02:00Z'
labels:
  - desktop
  - performance
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's picture cache (XDG cache ost/photos: each picture's .jpg, its .round.png since TASK-0853, .etag, .none and .checked) has no size cap, so it grows without bound on a long-lived profile. Measured 2026-12-18 on the test profiles (a tenant of a handful of people): testpc1 1.8 MB (161 pictures, 9 KB on average, the largest 32 KB), testpc2 1.7 MB (102). The round PNG TASK-0853 adds is about twice a picture's JPEG (68 KB for the largest 32 KB one), and a picture is kept per name it was asked with. So a person costs up to about 100 KB, and a profile that has seen a few thousand people over months reaches hundreds of MB.

A picture shown is refreshed once it's older than PHOTO_TTL, which writes its .checked. So "not checked for 30 days" means "not shown for 30 days", with no extra bookkeeping.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Once a day at most (the first prefetch of a run, or a day after the last sweep), every picture whose newest write or check is more than 30 days old is removed: all its files (.jpg, .round.png, .etag, .none, .checked), each picture under its photo_store_lock
- [x] #2 If the cache is still above about 150 MB, the pictures checked least recently go next until it is under the cap
- [x] #3 Files that aren't a picture's are left alone: team-<oid>.etag notes, chat-<h>.pic notes (each removed only with the picture it describes, if at all), and anything unknown
- [x] #4 A picture removed while an avatar shows it is fetched again on its next ask, with no ? and no broken image: the avatar keeps its shown picture until the new one comes
- [x] #5 Rust tests cover the age rule, the cap's order, the lock (a sweep waits for a store under way), and the files left alone; the sweep's time on a cache of 5,000 pictures is measured and stays under 1 s
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A picture's files are told from the rest by name (picture_file_key: photo_key's <kind>-<oid key>-<8 hex>, then .jpg/.round.png/.etag/.none/.checked); team ETag notes, chat notes, temporary files, the .swept mark and unknown files are never a picture's.
2. sweep_photo_cache(dir, max_age, cap): group a picture's files, its newest write or check, its size; least recently checked first, remove those past 30 days, then while the cache is above the cap; each under its photo_store_lock, re-checked there (a store or refresh since keeps it).
3. Daily at most: prefetch_photos runs it off-thread when the .swept mark is a day old (mark written first); the old temporary files' sweep joins it.
4. The Backend forgets the swept pictures (swept_entries) and says photoReady for their ids; Avatar.qml keeps the shown picture until the new one comes.
5. Tests: Rust (files told apart, age, cap order, the lock, the 5,000-picture timing, the forgetting), QML (a swept picture stays shown until fetched again); box-tested.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built (2026-12-19): picture_file_key, sweep_photo_cache (age rule then the cap, least recently checked first, each picture under photo_store_lock and re-checked there), sweep_photo_cache_when_due (a .swept mark; at most daily; off-thread), swept_entries + Backend::forget_swept_photos (photoReady for the swept ids).
- Tests (ghbuild harness-tests photo_cache_: 6 run, 0 failed; clippy clean): files told apart, the age rule (an old picture checked recently stays), the cap's order, the lock (the sweep waits for a store; a refresh meanwhile keeps the picture), 5,000 pictures (15,000 files; 3,500 removed) swept in under a second on GitHub's runner (asserted), only swept pictures forgotten. QML: a swept picture stays shown until fetched again (red drilled).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The picture cache now has a size cap: once a day at most, pictures not checked (shown) for 30 days go, then the least recently checked while the cache is above 150 MB.

- sweep_photo_cache: a picture's files are told apart by name (photo_key's keys with .jpg, .round.png, .etag, .none, .checked); team ETag notes, chat notes, temporary files and unknown files are never removed (they count towards the size). Least recently checked first: pictures past 30 days go whole, then more while above the cap; each under its photo_store_lock and re-checked there, so a store or refresh under way keeps it.
- Run off-thread from prefetch_photos when the cache's .swept mark is a day old (the old temporary files' sweep with it).
- The Backend forgets swept pictures and says photoReady: avatars keep the shown picture until it's fetched again, with no initials, ? or broken image.

Tests: 6 Rust tests (files told apart, age, cap order, lock, 5,000 pictures under 1 s, forgetting) and a QML test (a swept picture stays shown until refetched).
<!-- SECTION:FINAL_SUMMARY:END -->
