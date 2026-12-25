---
id: TASK-1044
title: A refused renewal of held tokens doesn't sign out another run's newer sign-in
status: To Do
assignee:
  - '@claude-coverage'
created_date: '2026-12-24T00:52:00Z'
updated_date: '2026-12-25T22:21:00Z'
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
- [ ] #1 When a refresh or token request made with held tokens (the keyring refused their save) is refused, the held tokens are dropped and the keyring is read once before anything is signed out
- [ ] #2 If the keyring then holds a sign-in for the same account that differs from the refused one, that sign-in is used and nothing is cleared; only a refusal of the keyring's own tokens ends the sign-in
- [ ] #3 A test with the keyring stand-in: run A holds tokens after a refused save, run B signs out and in again, A's refresh is refused; B's sign-in stays in the keyring and A goes on with it
<!-- AC:END -->
