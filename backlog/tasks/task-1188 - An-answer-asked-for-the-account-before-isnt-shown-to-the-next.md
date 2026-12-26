---
id: TASK-1188
title: An answer asked for the account before isn't shown to the next
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-26T03:19:00Z'
labels:
  - accounts
  - start
dependencies:
  - TASK-0909
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A read asked while one account is signed in can come back after another account's views have taken its place: Quick views (Mentions, Saved, Followed and the others) take the answer of channel_action whoever is signed in by then, so an answer still on its way when the account changes shows the account before's rows again, unless the new account's own read comes after it and succeeds. The raw answers the views keep for the identity masking (channel_result_raw, and Find in chat's and the search page's ones to be checked) aren't emptied with the views either, and a masking change publishes them again. The next account sees nothing that was asked for or kept for the account before.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One account counter in the backend, raised where an account's views go (another account's load, a refused sign-in, sign-out); channel_action takes it at the call and drops its answer when it has moved on
- [ ] #2 Every other read that publishes names or texts goes through the same check; the task's notes list them (by qt.queue with a set_*_json or *_result), each as guarded, harmless or already checked
- [ ] #3 The kept raw answers and the shown properties are emptied together with the views
- [ ] #4 Tests: an answer that comes after the change publishes nothing, one before it does, and a masking change after the change publishes nothing of the account before; each red without its line
<!-- AC:END -->
