---
id: TASK-0827
title: >-
  Calls: each call keeps its own transport-wide sequence id (a held meeting
  resumes with its own)
status: To Do
assignee: []
created_date: '2026-12-15T11:57:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The id of the transport-wide sequence extension, which our RTP packets are stamped with and the processor's are read by, is process-wide (twcc::CURRENT_ID). A session sets it when it starts, and every session's end resets it to 3. A meeting answered after a lobby move uses id 5. If a 1:1 call is answered while that meeting is on hold and then ends, the meeting resumes stamping and reading id 3. The processor then finds no sequence numbers to give feedback on, and we record none of its packets, so our send-side estimate starves and the processor can't size the video it sends us. Found while reviewing #640, which has 1:1 calls set the id too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each call session stamps its RTP packets and reads the peer's transport-wide sequence with the id it negotiated, whatever other calls start or end meanwhile
- [ ] #2 The process-wide id and its reset when a call ends are gone
- [ ] #3 Tests: a second call with another id, started and ended, leaves the first call's id alone; a 1:1 call that ends while a meeting is held leaves the meeting stamping and reading its own id
<!-- AC:END -->
