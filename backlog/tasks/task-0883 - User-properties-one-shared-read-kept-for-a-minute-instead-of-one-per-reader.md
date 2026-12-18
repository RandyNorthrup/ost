---
id: TASK-0883
title: 'User properties: one shared read, kept for a minute, instead of one per reader'
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-18T16:04:00Z'
updated_date: '2026-12-18T16:08:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/client.rs
  - src/api/preferences.rs
  - src/api/messages.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-measures (2026-12-17, OST Test 2): OST read GET /v1/users/ME/properties 10 times at start (9 of them within a second, one per reader: favorites, personal settings, call accessibility, all properties, reaction preferences, teams order, read receipts, channels layout) and once more with every chat list read (16 times in the 19:05 run). That endpoint drew the run's only HTTP 429 (Retry-After 180 s, 19:08:58 UTC), which held every chat-service call for 144 s. Teams 26304's start-up reads it 0 times.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Readers of the whole user properties (GET /v1/users/ME/properties) asking at once share one request, and a read within a minute of the last one uses its answer
- [ ] #2 Changing a user property here (a PUT or DELETE of /v1/users/ME/properties?name=...) makes the next read ask the service again, also when a read was on its way meanwhile
- [ ] #3 An account with no properties (404 UserProperties not found) reads as before for every reader; a throttle, a server error or a failed connection isn't kept
- [ ] #4 A test holds start-up's readers together to one request, and covers the minute, a write, and the 404
<!-- AC:END -->
