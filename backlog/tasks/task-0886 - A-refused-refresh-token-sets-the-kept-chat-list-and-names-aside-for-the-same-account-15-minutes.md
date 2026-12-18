---
id: TASK-0886
title: >-
  A refused refresh token sets the kept chat list and names aside for the same
  account, 15 minutes
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-18T18:16:00Z'
updated_date: '2026-12-18T18:18:00Z'
labels:
  - privacy
  - performance
  - 0.6.1
dependencies: []
references:
  - src/auth/oauth.rs
  - src/config/mod.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's 2026-12-18 17:58 UTC re-measure: OST Test 2's refresh token was refused at start, clear_stored_sign_in removed chat-names.json and chat-list.json, and the desktop renewed the same account's sign-in silently 22 s later: the start read the whole list and all 18 untitled group chats' threads again. Teams keeps its local store across token renewals. Decided with the coordinator (2026-12-18): an explicit sign-out still wipes at once; an involuntary end moves the two files aside, tagged with the account's MRI, restored only if the same MRI signs back in within 15 minutes; any other account's sign-in deletes them before anything is loaded, and so does the 15 minutes passing, checked at the next start too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When the sign-in ends because its refresh token was refused, chat-names.json and chat-list.json are moved aside with the account's MRI and the time, not deleted
- [ ] #2 The same MRI signing back in within 15 minutes gets them back before anything is loaded; any other account's sign-in deletes them at once
- [ ] #3 Once 15 minutes have passed they are deleted, also at the next start (they never outlive a crash); an explicit sign-out still deletes the files and anything set aside at once
- [ ] #4 Tests: same MRI within 15 minutes restores, a different MRI deletes, the timeout deletes, an explicit sign-out wipes
- [ ] #5 The threat-model/privacy documentation says what is kept, for how long and for whom
<!-- AC:END -->
