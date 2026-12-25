---
id: TASK-1027
title: >-
  A locked keyring at a token save no longer signs the account out at the next
  start
status: Done
assignee:
  - '@claude-coverage'
created_date: '2026-12-23T13:04:00Z'
updated_date: '2026-12-25T22:21:00Z'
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
- [x] #1 A token save the locked keyring refuses keeps the file naming the keyring when the identity on disk is the same account (tenant and object id); the next start signs in with the keyring's copy
- [x] #2 Another account, or an unknown identity, signing in while the keyring is locked: the next start does not read the earlier account's copy
- [x] #3 In the same run, a load after such a save uses the newer tokens held in memory without asking the keyring; the next save after the keyring is unlocked puts them in the keyring
- [x] #4 A sign-out while the keyring is locked (the user's, a refused sign-in's, a policy refusal's) stays signed out at the next start
- [x] #5 Another run of the profile signing out: this run doesn't carry on with its memory copy at the next load
- [x] #6 Settings says OST couldn't save the latest sign-in to the keyring and, if it's locked, to unlock it (saved at the next renewal), rather than that the next start asks to sign in; the keyring refusing for another reason is worded the same, as OST can't tell them apart
- [x] #7 Tested against the device fixtures' Secret Service stand-in, the FakeStore unit tests and the card's QML test, each change red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Known behaviour, outside this task: a run with no keyring at all keeps its sign-in in memory only, and if another run of the profile signs out meanwhile, this run carries on with its memory copy at its next load (the file names no keyring either way, so the two cases look alike). Only copies held for a keyring the file named (keyring_of) are let go when the file stops naming it.
- Goes to main (push-order item 9), not 0.6.4.

Coordinator review (2026-12-24): the card's text no longer says the keyring is locked, since KeyringLocked also covers a keyring failing otherwise; the card moved to TokenStoreCard.qml (a pure move) and got tst_token_store_card.qml (shown with title and text and no switch when the save was refused, hidden with the keyring, the switch in memory; three drills red). A refusal of held tokens after another run signed out and in again as the same account would clear that run's keyring sign-in (filed as its own task).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A token save the locked keyring refuses no longer signs the account out at the next start (#928). When the save is for the same account (tenant and object id) the config file names, the file keeps naming the keyring, so the next start signs in with the keyring's earlier copy (a refused copy renews silently, TASK-0492); in the same run the newer tokens held in memory are used, and the next save after the keyring is unlocked puts them there. Another account or an unknown identity signing in, and every sign-out, still un-name the keyring, and another run's sign-out lets this run's memory copy go at its next load. Settings says OST couldn't save the latest sign-in to the keyring and, if it is locked, to unlock it (TokenStoreCard.qml). Tested against the device fixtures' Secret Service stand-in, the FakeStore unit tests and tst_token_store_card.qml, each change red-drilled.
<!-- SECTION:FINAL_SUMMARY:END -->
