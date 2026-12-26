---
id: TASK-1179
title: User actions under a hold wait it out as Teams' do, background reads don't
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T00:10:00Z'
updated_date: '2026-12-26T05:41:00Z'
labels:
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's chat-service transport retries every call after a 429: its retry policy (web worker inner~4, ECS ChatService defaults) treats THROTTLED as always retryable, up to maxRetryCount 4, each wait max(Retry-After, min(300 s, 1 s x 2^n)). OST's client::chat_gate (TASK-0728) refuses a chat_* call at once when more than 2 s of a hold are left, which is right for background reads (it protects the service and the gate's waiters) but makes a person's own action fail where Teams' goes through: a reaction, a message's edit or delete, a pin, a rename, mark unread, a member change. Only message sends have their own retry (the outbox). Seen 2026-12-25: a 180 s hold refused a scheduled message's cancel (that one is covered by the wait built for it in its own task; this task reuses the same helper for the rest).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A person's own chat-service actions wait out a hold (up to Teams' 4 tries, each max(Retry-After, backoff)) through the one wait helper, instead of being refused at once; background reads keep being refused as TASK-0728 has them
- [ ] #2 While an action waits, its place in the UI says so (as Teams shows it, read from the bundle first); a final failure says so where the action was made
- [ ] #3 A wait ends early at quit, sign-out or an account change, and the action never runs with another account's client
- [ ] #4 Tests with a 429 then 200 for each action kind (one request reaches the server once), red-drilled
<!-- AC:END -->
