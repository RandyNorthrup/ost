---
id: TASK-1204
title: >-
  A waiting edit, delete, undelete or reaction survives quitting, as Teams'
  Offline Actions Manager
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T08:23:00Z'
labels:
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 keeps a person's message actions that are still waiting (an edit, a delete, an undelete, a reaction added or removed) in its Offline Actions Manager: IndexedDB "offline-actions-manager" v4, store OAMData, up to 10 tries across sessions and 48 h before it gives up; a 429 counts as retryable. So a waiting edit or delete still reaches the server after Teams is quit and started again. OST waits a hold out for these actions within one run only (TASK-1179); at quit a waiting one is gone. OST already keeps a waiting cancel of a scheduled message across starts (desktop/src/scheduled_cancels.rs, TASK-1178) and its unsent messages in the outbox's offline queue (src/api/outbox.rs). Teams' texts for these rows: "Failed to edit." / "Edit failed", "Failed to delete." / "Delete failed".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One store and one runner with TASK-1178's kept scheduled cancels, not a second one beside it; the plan says whether OST's unsent messages (the outbox's offline queue) belong in it, and why
- [ ] #2 The store is bound to the account by object id, kept in the profile with mode 0600, and gone at sign-out and when the account is removed
- [ ] #3 Per message, edit, delete and undelete never overtake each other; a later action replaces an earlier waiting one of the same kind
- [ ] #4 Before a kept edit or delete is sent at the next start, the message is read: changed or deleted elsewhere meanwhile drops ours, never overwriting newer text
- [ ] #5 A kept action expires after 48 h as Teams'; a dropped one shows its row as failed with Teams' words (an edit's text still reachable), not nothing
- [ ] #6 OST_* tests with two starts in a row, and with another account signing in between (nothing of the first account's is sent), each red-drilled
<!-- AC:END -->
