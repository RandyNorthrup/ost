---
id: TASK-0916
title: >-
  Opening a chat: no read the service already answered as missing, and one read
  of the conversation
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-19T15:41:00Z'
updated_date: '2026-12-19T15:55:00Z'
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
- [ ] #3 The 403 on a chat's read horizons is explained (whose chat, why: left, a meeting chat's rule, or other) and handled as Teams handles it (its bundle and its own requests for the same chat), with no retry of what Teams takes as final
- [ ] #4 A test counts an open's requests against the mock services (a missing drafts list and rcmetadata included) and a re-measure of the ten opens on testpc2 shows the count
- [ ] #5 An open runs its round once: what asked for the three second rounds in TASK-0849's re-run is found (a load asked for while the open's ran: the call site is now logged), and it no longer reads the chat again
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-19 (compose agent):
- Drafts, rcmetadata (404) and read horizons (403) are kept as missing in api::missing. They are asked again after a write here or a push: 48:drafts; 48:saved, 48:threads or 48:reminders for any rcmetadata; a push naming the chat for its read horizons.
- The conversation read is shared (thread_read::conversation_view); the suggested replies read the msnp24Equivalent view now.
- The 403: "OST meet now check 3" (19:64969f87…@thread.v2, a Meet now chat) answers 403 "You don't have access to this" to GET /v1/threads/{id}/consumptionhorizons. Teams 26334 read only its page in the same run, never its read horizons. Teams' request builder is thread_consumptionhorizons (eJ4) in precompiled-shared-worker-a4bc541cdf3e6f62.js; the rule that skips the chat isn't found yet. OST now shows no receipts there and asks again only after a push names the chat.
- The repeated rounds: the re-run's 10th name ("OST TEST compose pane check") matched the 9th chat's row ("… check 2") in both clients, so the 9th was opened twice. OST's re-select read the chat again; Teams' read nothing. Three more second rounds came from a load asked for while the open's ran. start_messages_load_as now logs the caller at debug ("messages load asked again while one runs") for the re-measure.
<!-- SECTION:NOTES:END -->
