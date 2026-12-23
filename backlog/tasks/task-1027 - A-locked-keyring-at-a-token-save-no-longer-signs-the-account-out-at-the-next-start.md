---
id: TASK-1027
title: >-
  A locked keyring at a token save no longer signs the account out at the next
  start
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-23T13:04:00Z'
updated_date: '2026-12-23T13:48:00Z'
labels:
  - auth
  - reliability
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the desktop keyring is locked as OST saves renewed tokens (KeePassXC or KWallet configured to lock with the screen, an unlock prompt dismissed or timed out), the save keeps the new tokens in memory and writes the config file without naming the keyring. At the next start the file names no keyring and holds no tokens: the account is signed out, though the keyring still holds an earlier sign-in that Microsoft still accepts (old refresh tokens are not revoked when a new one is issued; a browser sign-in's later tokens carry its first one's 24 hours). Quitting between the failed save and the next renewal's save is enough.

The file keeps naming the keyring when the save is for the same account (tenant and object id) the file names, so the next start reads that earlier copy (a refused copy renews silently, TASK-0492); in the same run the newer tokens held in memory are used and the next save puts them in the keyring. A sign-out, or another account signing in, still un-names the keyring.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A token save the locked keyring refuses keeps the file naming the keyring when the identity on disk is the same account (tenant and object id); the next start signs in with the keyring's copy
- [ ] #2 Another account, or an unknown identity, signing in while the keyring is locked: the next start does not read the earlier account's copy
- [ ] #3 In the same run, a load after such a save uses the newer tokens held in memory without asking the keyring; the next save after the keyring is unlocked puts them in the keyring
- [ ] #4 A sign-out while the keyring is locked (the user's, a refused sign-in's, a policy refusal's) stays signed out at the next start
- [ ] #5 Another run of the profile signing out: this run doesn't carry on with its memory copy at the next load
- [ ] #6 Settings says the keyring is locked and the latest sign-in is saved at the next renewal, rather than that the next start asks to sign in
- [ ] #7 Tested against the device fixtures' Secret Service stand-in and the FakeStore unit tests, each change red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Known behaviour, outside this task: a run with no keyring at all keeps its sign-in in memory only, and if another run of the profile signs out meanwhile, this run carries on with its memory copy at its next load (the file names no keyring either way, so the two cases look alike). Only copies held for a keyring the file named (keyring_of) are let go when the file stops naming it.
- Goes to main (push-order item 9), not 0.6.4.
<!-- SECTION:NOTES:END -->
