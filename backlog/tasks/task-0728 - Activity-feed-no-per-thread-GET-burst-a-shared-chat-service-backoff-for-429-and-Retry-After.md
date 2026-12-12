---
id: TASK-0728
title: >-
  Activity feed: no per-thread GET burst; a shared chat-service backoff for 429
  and Retry-After
status: To Do
assignee: []
created_date: '2026-12-12T02:33:00Z'
labels:
  - perf
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen 2026-12-12 on testpc1 (ost-test1, spatest log of a 02:28:24 UTC run): 22 HTTP 429s, all GET {chat service}/v1/threads/{id}?view=msnp24Equivalent (amer.ng.msg.teams.microsoft.com), within ~0.8 s (02:29:05.22-06.00), 41 s after start; 20 from activity ("activity: thread ... not read"). Cause: activity::resolve (src/api/activity.rs:483-488) calls thread_facts for every thread its feed items name, four at a time (chunks(4) + join_all), and thread_facts makes two GETs per thread (/v1/users/ME/conversations/{id} and /v1/threads/{id}): a feed naming 20+ threads sends ~40 requests in under a second. A 429 is not cached (asked again next time) and Retry-After is ignored on this path, so every feed refresh repeats the burst; chat_sync honours Retry-After (5 s doubling to 5 min) but the other chat_get callers have no shared backoff. ost-test1 is shared by several OST instances, which adds to the same per-user quota.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Capture what Teams 26334 does for the same activity feed: whether it GETs threads per item at all, and its 429 handling
- [ ] #2 No per-thread GET burst: batch or bound the concurrency, and cache failures briefly
- [ ] #3 A shared chat-service backoff honours 429 and Retry-After for every caller, not just chat_sync
- [ ] #4 A test shows a 429 makes all chat-service callers back off
<!-- AC:END -->
