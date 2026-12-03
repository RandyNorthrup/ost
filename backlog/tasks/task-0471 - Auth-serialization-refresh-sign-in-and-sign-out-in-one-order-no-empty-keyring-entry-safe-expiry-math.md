---
id: TASK-0471
title: >-
  Auth serialization: refresh, sign-in and sign-out in one order; no empty
  keyring entry; safe expiry math
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T06:46:00Z'
updated_date: '2026-12-03T09:56:00Z'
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
- [x] #1 Concurrent refresh() callers make one refresh; refresh_expired() renews under the lock without dropping it
- [x] #2 A refresh, mint or sign-in that finishes after Sign Out saves nothing (the user stays signed out); a new sign-in clears minted, brokered and Loop tokens
- [x] #3 A personal account's rotated refresh token is saved even when a later step fails or when it was used for another audience
- [x] #4 A refresh token Azure AD refuses (session ended) signs the profile out, and the desktop shows the sign-in
- [x] #5 A save with no tokens removes the keyring entry (or sealed file) and writes tokens_in_keyring = false
- [x] #6 expires_in values are clamped and added with checked/saturating arithmetic (tokens.rs, aad.rs, broker.rs, token_cache.rs); a pre-1970 clock doesn't panic
- [x] #7 Unit tests cover coalescing, sign-out during refresh, empty-secret keyring delete and expiry overflow; live check on a test PC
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main (after TASK-0458/#165): all five items still reproduced in the code. refresh_expired dropped REFRESHING before refresh(); refresh() never re-checked; sign_out/store_sign_in didn't serialize; save_with wrote an empty keyring entry; access_token_expiring dropped a personal account's rotated refresh token; the broker NAA cache wasn't cleared on a new sign-in; expires_in sums were unchecked (token_cache.rs from #165 too).
- Design: REFRESHING (tokio) coalesces forced refreshes with a done counter. A separate std-mutex Session counter is bumped by sign-out and each new sign-in, and every save from a refresh, rotating mint or forced sign-out commits only in its own session. It's a std mutex, so the GUI thread's sign_out never waits on network requests. Sign-in and sign-out clear minted/brokered/Loop tokens after the save; the TokenCache and broker generation guards drop mints started before.
- Config cache: every save goes through write_private (invalidates the cache). A refresh reads the session before loading the config, so it never starts from a config a sign-out already replaced.
- Forced sign-out: only needs_renewal errors from the primary refresh (refresh/refresh_expired), not per-scope mints (interaction_required for one audience doesn't sign out). The desktop's startup refresh now shows the sign-in for a work account too when the profile was signed out.
- broker.rs: only the cache generation and expiry clamp; NAA trust untouched (Q13/TASK-0462 merged meanwhile; rebased clean).
- Dev hook OST_TEST_TOKEN_LIFETIME (dev-hooks builds only), documented in docs/desktop.md.
- Tests: 67 auth::/config:: lib tests on testpc1; auth:: on a GitHub runner (run 47064646650), with the new tests listed in the PR.
- Live (linuxlt, throwaway OST_PROFILE=q4auth with its own XDG_CONFIG_HOME, ost-test3, OST_TEST_TOKEN_LIFETIME=420): signed in (keyring entry, tokens_in_keyring = true); one refresh per shortened expiry (08:36:07, 08:38:10); teams-cli logout removed the entry (secret-tool lookup rc=1) and the file kept only auth_flow; a second save created no entry; signed in again via OST (entry back, refresh at 08:55:03); finally logged out and removed the profile's web data and folders.

- Codex (2 P2, fixed in 9d357b6b): only a full renewal satisfies a waiting refresh(); a personal mint queued behind a sign-out or another account's sign-in is refused. Codex re-review clean at 9d357b6b.

- Rebased onto #171 (TASK-0455): its store_sign_in REFRESHING lock matches H3.4. The sign-in's commit now also counts as a renewal (a refresh() queued behind it uses the new tokens). Test work_queued_behind_a_sign_in_keeps_to_the_new_session models the start's chat-list load beside the silent renewal.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Refresh, sign-in and sign-out now run in one order, so a sign-out can't be undone by a late refresh and no empty keyring entry is left (review batch 7: H3.1-H3.4, M6). PR #174.

Changes:
- oauth.rs:
  - REFRESHING coalesces: callers that find a token refused at once share one full refresh. refresh_expired renews under the lock.
  - A Session counter is moved on by sign-out and each new sign-in. A refresh, rotating mint or forced sign-out saves only in its own session.
  - A personal account's rotated refresh token is saved on failure and when minting other audiences.
  - A refused refresh token signs the profile out.
  - A new sign-in holds the lock, drops the earlier sign-in's tokens and clears minted, brokered and Loop tokens.
- config: a save with no tokens deletes the keyring entry (or sealed file) and writes no tokens_in_keyring.
- broker.rs: the cache keeps no token minted before a clear, and the expiry is clamped (NAA trust untouched).
- tokens.rs: lifetime()/deadline() clamp to 30 days and add with checks (used in aad.rs, broker.rs, token_cache.rs); StoredToken uses saturating sums and no longer panics on a pre-1970 clock; the device-code poll interval is clamped.
- backend.rs: a refused refresh shows the sign-in for a work account too.
- OST_TEST_TOKEN_LIFETIME dev hook (dev-hooks builds only).

Tests: unit tests for concurrent refresh coalescing, sign-out during a refresh, a forced sign-out ending only its own session, a new sign-in dropping earlier tokens, an empty save deleting the keyring entry, and expiry overflow (tokens, token_cache, aad). auth::/config:: lib tests pass; CI green.

Live check (linuxlt, throwaway profile, ost-test3): sign-in, one refresh per shortened expiry, logout removed the keyring entry with none recreated, signed in again and refreshed; cleaned up afterwards.

Not verified live: the sign-out race and a refused refresh token (unit-tested), and a personal account's rotation (the machine's personal slot is taken).
<!-- SECTION:FINAL_SUMMARY:END -->
