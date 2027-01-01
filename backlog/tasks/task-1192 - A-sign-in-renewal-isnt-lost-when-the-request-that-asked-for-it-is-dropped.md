---
id: TASK-1192
title: A sign-in renewal isn't lost when the request that asked for it is dropped
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-26T05:03:00Z'
updated_date: '2026-12-27T19:00:00Z'
labels:
  - auth
  - bug
  - personal-accounts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by reading the code (in TASK-1172's review), not observed: `oauth::refresh()` and `refresh_expired()` run the renewal inside the caller's own future. `Refreshes::coalesced` awaits it in place and nothing is spawned, so a caller dropped mid-renewal (a timeout, a cancelled sync, a hang-up) drops the renewal with it.

If that happens between Azure AD's answer and `config.save()`, a personal account's refresh token has been rotated (the one used is spent) but the new one is never saved. `renew_locked`'s error path, which keeps a rotated token, isn't reached either.

Whether Microsoft still takes the old refresh token afterwards hasn't been measured: this is a risk to close, not a sign-out anyone has seen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 refresh() and refresh_expired() run to their save whoever drops the caller, still coalesced under one lock; with a red drill
- [x] #2 The minting paths that rotate a personal account's refresh token outside renew_locked (access_token_expiring and the broker's) are looked at, and covered or shown to be safe; with a red drill for each one covered
- [x] #3 A sign-out during a detached renewal still wins (SESSION.commit), with a test and a red drill
- [x] #4 The multi_thread tests get their config into the spawned task without weakening what they check; with a red drill
- [x] #5 A caller that detaches its own renewal no longer needs to: such a helper goes if it's no longer needed, the caller's tests still green; with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests in src/auth/oauth_to_its_save_net_tests.rs, unless another file is named.

AC #1: refresh() and refresh_expired() run in to_its_save (src/auth/oauth.rs), a task of its own that holds the one refresh lock: a_renewal_whose_caller_is_dropped_still_saves, a_dropped_work_renewal_is_shared_and_a_failed_one_keeps_its_token.

AC #2: mint_rotating, for the token requests that rotate a personal account's refresh token, runs there too (the first test's third case). The broker takes only work accounts, whose refresh token it doesn't spend: the_broker_spends_no_personal_refresh_token.

AC #3: a_sign_out_during_a_dropped_renewal_wins, for each of the three ways.

AC #4: the test's settings and server go into the task with it: a_renewal_on_another_thread_is_still_its_tests.

AC #5: call_account's renew_to_the_end is gone; a_renewal_runs_to_its_save there is still green, and red with the renewal awaited in place.

The end of the app waits up to 3 seconds for a renewal under way, teams-cli's up to 5 (renewal_saved). The two calls in main.rs have no test.

Two cloud runs 2026-12-27, together with TASK-1044: 20 broken-on-purpose changes, each red in the tests written for it; then 6,516 tests passed, 0 failed, clippy clean. Not measured: whether Microsoft still takes a spent refresh token.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A sign-in renewal runs to its save whoever stops waiting for it, and the program's end waits a few seconds for one. A sign-out during it still wins.
<!-- SECTION:FINAL_SUMMARY:END -->
