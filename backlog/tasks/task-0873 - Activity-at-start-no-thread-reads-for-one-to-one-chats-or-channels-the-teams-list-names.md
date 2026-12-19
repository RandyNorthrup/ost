---
id: TASK-0873
title: >-
  Activity at start: no thread reads for one-to-one chats or channels the teams
  list names
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-17T14:37:00Z'
updated_date: '2026-12-17T15:42:00Z'
labels:
  - bug
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/activity.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0849's measurement (2026-12-17 13:42 UTC, OST Test 2, a second start): right after the start, Activity's names for its items (activity.rs resolve, thread_facts) read 6 one-to-one chats' threads (one of them three times at once, from Activity loads running side by side) and a channel's conversation and thread. Teams 26304 makes no thread read at start. A one-to-one chat has no topic, team or backroom kind to read; the channel was read because the start reads the teams list and Activity at the same time, so the teams list hadn't named it yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Activity names a one-to-one chat's item without reading its thread or conversation
- [x] #2 A channel the teams list names is named from it, Activity waiting for the start's teams list read (a few seconds at most) rather than reading the channel's thread
- [x] #3 The same thread asked for by Activity loads running side by side is read once
- [x] #4 A test counts no thread or conversation reads for Activity items in one-to-one chats and listed channels at a cold start, and one read for a thread asked for twice at once
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- TASK-0849 measurement (2026-12-17 15:00 UTC, #694 build, OST Test 2): the start's thread reads besides group names: 6 one-to-one chats (3 of them begin with OST Test 2's own id; none in the chat list), 1 channel (not named yet), the open chat 4 times (pins, members, meeting check: TASK-0849's next follow-up). All six one-to-one reads came from Activity's resolve (thread_facts), right after the 48:notifications read.
- Fix: thread_facts gives a one-to-one chat (19:…@unq.gbl.spaces) its facts without a read (no topic, team or backroom kind); resolve waits (8 s at most) while a teams list read is under way (list_teams_csa counts its reads; the start runs load_teams and load_activity together); a lock per thread so concurrent Activity loads read a thread once.
- Test: a_start_reads_no_thread_for_one_to_one_chats_or_listed_channels (activity_net_tests). GitHub: clippy clean; 4416 tests pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Activity no longer reads one-to-one chats' or the start's channels' threads to name its items; Teams 26304 reads none.

Changes (src/api/activity.rs, src/api/teams.rs):
- A one-to-one chat's facts need no read (no topic, team or backroom kind).
- A channel item waits (8 s at most) while a teams list read is under way, then is named from it (the start reads the teams list and Activity together).
- One read per thread at a time: Activity loads side by side no longer read the same thread at once.

Test: a_start_reads_no_thread_for_one_to_one_chats_or_listed_channels counts no thread or conversation read for a one-to-one chat and a channel the start's teams list names, and one read of a thread asked for twice at once.
<!-- SECTION:FINAL_SUMMARY:END -->
