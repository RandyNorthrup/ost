---
id: TASK-1044
title: A refused renewal of held tokens doesn't sign out another run's newer sign-in
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-24T00:52:00Z'
updated_date: '2026-12-27T19:00:00Z'
labels:
  - auth
  - keyring
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two OST runs on one profile. The keyring refuses run A's save (locked or failing), so A holds the newer tokens in memory while the file and keyring keep the earlier sign-in (TASK-1027). The person then signs out and in again as the same account in run B: the file names the keyring for that account again, with B's fresh tokens there. A's next load sees the same account and goes on with the tokens it held, from before B's sign-out. If Microsoft refuses them, A ends the stored sign-in (oauth.rs end_stored_sign_in -> clear_tokens): it deletes the keyring entry, which is now B's good sign-in, and rewrites the file without tokens, so both runs are signed out. Found reading TASK-1027's change (coordinator's question, 2026-12-24).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When a refresh or token request made with held tokens (the keyring refused their save) is refused, the held tokens are dropped and the keyring is read once before anything is signed out
- [x] #2 If the keyring then holds a sign-in for the same account that differs from the refused one, that sign-in is used and nothing is cleared; only a refusal of the keyring's own tokens ends the sign-in
- [x] #3 A test with the keyring stand-in: run A holds tokens after a refused save, run B signs out and in again, A's refresh is refused; B's sign-in stays in the keyring and A goes on with it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests in src/auth/oauth_held_net_tests.rs, with the keyring stand-in.

AC #1, a renewal: when the held refresh token is refused, renew_locked (src/auth/oauth.rs) reads what is stored before it ends anything. AC #1, a token request: a refusal has the held tokens renewed, and that renewal's refusal decides. The request's own refusal doesn't drop them: it can be about the request alone (a missing consent), and they may be a personal account's only good ones. a_request_refused_for_itself_keeps_the_held_tokens.

AC #2: a_refusal_of_the_keyrings_own_token_ends_the_sign_in, another_accounts_sign_in_is_neither_ended_nor_used, and nobody_is_signed_out_while_the_keyrings_sign_in_isnt_refused (a keyring that can't be read ends nothing). A renewal from before a sign-in in the same run uses nothing of the new one: a_renewal_from_before_a_sign_in_spends_nothing_of_the_new_one.

AC #3: refused_held_tokens_give_way_to_another_runs_sign_in.

Two cloud runs 2026-12-27, together with the change that lets a renewal run to its save: 20 broken-on-purpose changes, each red in the tests written for it; then 6,516 tests passed, 0 failed, clippy clean. Not tried with a real locked keyring.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
When Microsoft refuses tokens OST only holds in memory, it goes on with the newer sign-in another OST window stored for the same account. Only a refusal of the stored sign-in itself ends it.
<!-- SECTION:FINAL_SUMMARY:END -->
