---
id: TASK-0881
title: 'A chat open reads its thread once: concurrent thread reads share one request'
status: To Do
assignee: []
created_date: '2026-12-17T19:59:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/chat.rs
  - src/api/msgactions.rs
  - desktop/src/backend_net_tests.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-measure (2026-12-17 19:06:57 UTC, OST Test 2 opening a 1:1 chat): the open asked GET /v1/threads/{id}?view=msnp24Equivalent three times within 30 ms (the open round's pinned ids, the chat's members, and another reader of the same thread), besides its page, conversation, read horizons and rcmetadata. Each reader of the thread (thread_member_ids, pinned_ids, thread_modality, chat_meeting, thread_live_call, member_mris, Activity's thread facts) sends its own request. TASK-0849 AC #3 asks for a check that holds a chat open's request count.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reads of the same thread made while one is on its way share its answer (or its error, with its HTTP status), one request
- [ ] #2 A read asked after the last one finished sends a new request (no cache), and a pin or unpin reads the thread afresh before writing
- [ ] #3 A test holds a chat open (its open round, its members and the thread's other readers together) to one thread read
<!-- AC:END -->
