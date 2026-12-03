---
id: TASK-0455
title: >-
  Chat list loads fast: cached batched names, publish on change, presence by
  recency
status: In Progress
assignee:
  - '@claude-chatlist'
created_date: '2026-12-03T01:48:00Z'
updated_date: '2026-12-03T03:44:00Z'
labels:
  - performance
  - chat-list
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy says loading takes forever. The chat list is slow at start and on every reload after a push: resolve_user_name makes one sequential Graph GET per 1:1 chat on each reload (about 15 s with 150 1:1 chats), ignoring the name caches; chats_json is republished every 60 s by the presence poll and on every push even when nothing changed, and about 26 QML bindings re-parse it; the presence poll sends one unchunked request and keeps the alphabetically last 300 watched people instead of the most recent ones. Smaller costs: deep clones of the chat list per reload, load_teams re-serializing teams_json, sequential team_tags, desktop.json re-read on every setting() call, and the MtmaHub timer running while the hub is hidden. Findings verified on 7b54ab60 (perf C-10, M-3, M-4, H-4).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A chat-list reload resolves 1:1 chat names from the name caches first and looks up the misses in batches, not one request per chat
- [x] #2 Failed name lookups are cached for a while (chat list and messages' person names) instead of being retried on every reload or page
- [x] #3 chats_json is published only when its text changes, and the presence poll republishes only when presence or notes changed
- [x] #4 QML parses the chat list once per change in a shared store instead of in each binding
- [x] #5 The presence poll sends batches of at most about 200 people concurrently, keeps the most recently asked-for people, and dedups case-insensitively in linear time
- [x] #6 Settings are read from desktop.json once and kept in memory with write-through; the MtmaHub timer runs only while the hub is shown
- [x] #7 Chat-list reload avoids deep copies of the conversation list; load_teams no longer round-trips teams_json; team tags are fetched concurrently
- [ ] #8 Unit tests cover the name caches and the presence recency fix
- [x] #9 Before and after timings on a test PC (cold start to chat list, a push-triggered reload, presence-poll CPU; three runs each) are recorded in the notes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Instrument: log overview/reload read and publish times and the presence poll's GUI-thread time.
2. Baseline on testpc1 (WSL) as ost-test1 (405 chats): origin/main + the logging only; three cold starts with a Notes-to-self send for a push reload; steady-state CPU over 2-minute windows.
3. Names: people_names (caches, short profiles per 50, Graph $batch per 20, negative cache with TTL) for the chat list, user_display_name, messages::person_name and name_events.
4. Chat list: no deep clones of older slices/raw convs.
5. QML: shared chatStore parse; Conversation.chatEntry from it.
6. Presence: chunked concurrent requests, recency watch list, HashSet dedup, publish only on change.
7. Settings cache with write-through; MtmaHub timer only while shown; load_teams without the JSON round trip; team tags four at a time.
8. Startup: load the chat list beside the silent sign-in renewal instead of after it (found while measuring).
9. Unit tests; after measurements; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Baseline (origin/main 6a611f67 + timing logs, testpc1 WSL, ost-test1, 405 conversations, load avg 6-16 from other agents' builds):
- Cold start to chat list shown: 87.5 s, 72.3 s, 47.2 s. The overview itself read in 8.2/10.5/7.9 s and published in 1.7/1.5/0.5 s; the rest was the wait for the browser sign-in's silent renewal (38 s in a probe run) before the chat list was even asked for. Two further launches under load 14-16 never showed the chat list within 300 s: the renewal hadn't finished.
- Push-triggered reload (Notes-to-self send): read 2.5 s, 4.0 s, 3.6 s; publish 28-38 ms.

Measured on testpc1 (WSL, debug harness builds from GitHub, ost-test1 = profile spatest, 405 conversations in 10 pages). Other agents' builds kept the box at load 2-16 and swapping, so wall times vary a lot; runs 4-6 were interleaved before/after.

Cold start, process start to chat list shown (s): before 87.1, 71.9, 46.6, 71.0, 77.6, 39.0 (plus two launches that hadn't shown it after 300 s, waiting on the renewal); after 83.7, 35.3, 43.7, 39.3, 32.8 (plus one that hadn't after 300 s: its QML was still loading at 6 min under swap). Interleaved pairs: 71.0 -> 43.7, 77.6 -> 39.3, 39.0 -> 32.8. Median 71.9 -> 39.3.
- Before, the overview started only once the browser sign-in's silent renewal was in (28.8-76.6 s after start); after, it starts as soon as the window is up, 3-12 s before the renewal lands.
- Publishing the first chat list (the QML parses): before 470-1730 ms (1084, 1730, 1547, 470, 965, 1280); after 101-331 ms (241, 331, 122, 101, 101).
- Overview read: before 7.9-14.7 s, after 7.2-12.7 s. The pages take 2-7 s either way; the rest took 4.5-12.5 s before and 3.8-6.4 s after (the name caches are empty at a cold start).

Push-triggered reload (a Notes-to-self send), read time (s): before 2.5, 4.0, 3.6, 2.7, 3.4, 5.9; after 1.6, 1.8, 1.1, 5.1, 10.5 (and 1.5, 2.3 on later pushes). Median 3.5 -> 1.7.
- Split at "chat list read": the pages take 0.9-1.9 s either way; the rest (names, meeting kinds, titles) took 1.1-2.2 s before (4.6 once) and 0.3-0.5 s after.
- The two slow after-runs (3.5 s and 9.4 s after the pages) were the first reload right after start while the account was being throttled (HTTP 429 on thread reads in the same second), which waits in the existing group-title retries (3 s, then 6 s). before-6 shows the same (4.6 s).

Steady state, ost-test1 signed in and idle, three 2-minute windows starting 90 s after the chat list showed (the poll asks about 11 people: this tenant has few):
- Process CPU per 2 min: before 5.9, 7.2, 10.7 s; after 6.3, 6.3, 6.6 s. That's 4.9-8.9 % of a core before and 5.2-5.5 % after. Most of it isn't the poll (timers, the web views), and load 2-12 from other agents' builds makes the windows noisy.
- The poll's GUI-thread work: before 20-61 ms every minute (528, 1117 and 5879 ms when the box was swapping), always republishing the chat list; after 0 ms in the 5 of 8 polls where nothing changed, and 31-50 ms (294 ms once) when a badge or note did.
<!-- SECTION:NOTES:END -->
