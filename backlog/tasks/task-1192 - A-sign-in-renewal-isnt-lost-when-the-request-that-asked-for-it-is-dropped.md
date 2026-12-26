---
id: TASK-1192
title: A sign-in renewal isn't lost when the request that asked for it is dropped
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-26T05:03:00Z'
updated_date: '2026-12-26T05:04:00Z'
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
- [ ] #1 refresh() and refresh_expired() run to their save whoever drops the caller, still coalesced under one lock; with a red drill
- [ ] #2 The minting paths that rotate a personal account's refresh token outside renew_locked (access_token_expiring and the broker's) are looked at, and covered or shown to be safe; with a red drill for each one covered
- [ ] #3 A sign-out during a detached renewal still wins (SESSION.commit), with a test and a red drill
- [ ] #4 The multi_thread tests get their config into the spawned task without weakening what they check; with a red drill
- [ ] #5 A caller that detaches its own renewal no longer needs to: such a helper goes if it's no longer needed, the caller's tests still green; with a red drill
<!-- AC:END -->
