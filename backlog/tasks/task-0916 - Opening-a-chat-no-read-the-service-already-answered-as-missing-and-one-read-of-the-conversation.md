---
id: TASK-0916
title: >-
  Opening a chat: no read the service already answered as missing, and one read
  of the conversation
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-19T15:41:00Z'
updated_date: '2026-12-19T15:47:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - desktop/src/backend_chat.rs
  - src/api/messages.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-run (2026-12-19 13:20 UTC, OST Test 2 on testpc2, Teams 26334.1703.5459.7547; OST main 69272b56f with #740, #764 and #778): opening the same ten chats 6 to 10 s apart cost OST 89 chat-service requests, Teams 11 (5 read-horizon reads, 5 read writes and 1 message page; the rest from its own store). For each open OST read the conversation twice (/conversations/{id} and /conversations/{id}?view=…), the page, the read horizons, rcmetadata and the thread, and /v1/users/ME/drafts, which answered 404 every time (10 of 10). rcmetadata answered 404 for 6 of the chats on each open. Three chats ran the open round two or three times; each had an error answer in it (a 404 rcmetadata, or a 403 on the read horizons of "OST meet now check 3"). Target: no higher than Teams (with the bigger local-store task that follows).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A drafts list or a chat's rcmetadata that answered 404 isn't asked again in the session until something here writes it (a draft saved, a save, follow or reminder) or a push names it, as #764 does for the 48: streams
- [ ] #2 An open reads the conversation once (the two reads shared)
- [ ] #3 An error answer in an open (a 403 or a 404) doesn't make the open round run again
- [ ] #4 The 403 on a chat's read horizons is explained (whose chat, why: left, a meeting chat's rule, or other) and handled as Teams handles it (its bundle and its own requests for the same chat), with no retry of what Teams takes as final
- [ ] #5 A test counts an open's requests against the mock services (a missing drafts list and rcmetadata included) and a re-measure of the ten opens on testpc2 shows the count
<!-- AC:END -->
