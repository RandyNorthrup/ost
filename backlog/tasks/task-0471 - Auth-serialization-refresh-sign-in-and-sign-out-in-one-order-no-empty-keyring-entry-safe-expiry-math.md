---
id: TASK-0471
title: >-
  Auth serialization: refresh, sign-in and sign-out in one order; no empty
  keyring entry; safe expiry math
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T06:46:00Z'
updated_date: '2026-12-03T06:47:00Z'
labels:
  - auth
  - review
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review findings H3.1-H3.4 and M6 (overall-verified.md batch 7).

- H3.1: a personal account's rotated refresh token is lost when a later step fails, or when a token is minted for another audience (access_token_expiring); a refresh token Azure AD refuses keeps being retried instead of signing out.
- H3.2: callers that find a token refused at once each run a full refresh (refresh() never re-checks; refresh_expired() dropped the lock before refresh()).
- H3.3: save_with writes an empty keyring entry at sign-out (tokens_in_keyring = true with nothing in it), and a refresh that finishes after Sign Out saves its tokens back (signs the user back in).
- H3.4: a new sign-in doesn't hold the refresh lock, keeps the earlier sign-in's tokens when a mint fails, and leaves the broker's NAA token cache (another account's tokens) in place.
- M6: expires_in from the network is added without a clamp (Instant + Duration panics on a huge value; the UNIX-time sum wraps; a pre-1970 clock panics).

Built so far: TASK-0458 (PR #165) added the expiry-aware single-flight token cache (token_cache.rs, cleared on sign-out/new sign-in) and the Config cache; REFRESHING existed but was dropped before refresh() and not taken by sign-in/sign-out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Concurrent refresh() callers make one refresh; refresh_expired() renews under the lock without dropping it
- [ ] #2 A refresh, mint or sign-in that finishes after Sign Out saves nothing (the user stays signed out); a new sign-in clears minted, brokered and Loop tokens
- [ ] #3 A personal account's rotated refresh token is saved even when a later step fails or when it was used for another audience
- [ ] #4 A refresh token Azure AD refuses (session ended) signs the profile out, and the desktop shows the sign-in
- [ ] #5 A save with no tokens removes the keyring entry (or sealed file) and writes tokens_in_keyring = false
- [ ] #6 expires_in values are clamped and added with checked/saturating arithmetic (tokens.rs, aad.rs, broker.rs, token_cache.rs); a pre-1970 clock doesn't panic
- [ ] #7 Unit tests cover coalescing, sign-out during refresh, empty-secret keyring delete and expiry overflow; live check on a test PC
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. oauth.rs: REFRESHING becomes a coalescing lock (refresh() returns the refresh that finished while it waited); refresh_expired() renews under the lock (no drop); a SESSION counter bumped by sign-out and new sign-ins, under which every refresh, mint and sign-in saves only if still the session it started in.
2. Personal: save the rotated refresh token on failure and when minting other audiences (access_token_expiring goes through the lock).
3. needs_renewal from the primary refresh signs the profile out; the desktop shows the sign-in.
4. Sign-in: under REFRESHING, drops the earlier sign-in's tokens, clears minted, brokered and Loop caches after the save; the broker cache gets a clear generation.
5. config save_with: no tokens deletes the keyring entry when one is named and writes tokens_in_keyring = false.
6. M6: tokens::lifetime/deadline helpers (clamp 30 days, checked add) in tokens.rs, aad.rs, broker.rs, token_cache.rs.
7. Tests; build and test on a test PC; live check sign-out/in and a shortened expiry.
<!-- SECTION:PLAN:END -->
