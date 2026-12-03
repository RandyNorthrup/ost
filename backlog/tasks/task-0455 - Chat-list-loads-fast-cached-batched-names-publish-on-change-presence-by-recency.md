---
id: TASK-0455
title: >-
  Chat list loads fast: cached batched names, publish on change, presence by
  recency
status: Done
assignee:
  - '@claude-chatlist'
created_date: '2026-12-03T01:48:00Z'
updated_date: '2026-12-03T09:09:00Z'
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
- [x] #8 Unit tests cover the name caches and the presence recency fix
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

After-runs on linuxlt (fc271e81 built there, ost-test1 = spatest, 406 conversations, load 9-12 from other agents' builds): reload read 2.2, 1.2, 1.0 s (and 0.8, 0.7 s on later pushes), of which 0.4-0.6 s after the pages; the overview started 4.5-11 s before the sign-in renewal landed. No linuxlt baseline: the baseline artifact had expired and linuxlt's build lock stayed busy, so the before/after comparison is the testpc1 one above.

Codex (PR #171) found that a refresh of the earlier session could save over a browser sign-in's renewed tokens (store_sign_in didn't take REFRESHING). Fixed in src/auth/oauth.rs, the same lock store_personal_sign_in already took. CI is green and Codex is clean at fc271e81.

Tests: api::chat::name_cache_tests (5), presence_watch::tests (3), backend::settings_cache_tests (1) and the updated backend::presence_watch_tests all pass on testpc2 and in CI.

- Codex (2nd round): a start-up load finishing after a failed renewal signed the account out could set signed_in again; the overview result is now dropped when has_credentials went false meanwhile (2a09a535).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The chat list shows sooner at start and reloads faster after pushes (PR #171).

Changes:
- Start: the chat list loads beside the browser sign-in's silent renewal, not after it. If that load fails on old tokens, it runs again once the renewal is in. store_sign_in now holds the refresh lock, so an older session's refresh can't overwrite the renewed tokens.
- Names (api::chat::people_names):
  - known names first;
  - then short profiles, one request per 50, refreshed hourly;
  - then Graph $batch, 20 per request, 4 at once;
  - misses are cached: 10 min for unknown people, 60 s after a failed request.
  - Used by the chat list, user_display_name, messages::person_name and name_events. This replaces one sequential Graph GET per 1:1 chat on every reload.
- QML: a shared chatStore parses chatsJson once per change. Conversation.chatEntry and the chat-list views read from it.
- Presence:
  - requests of at most 200, sent at once;
  - watched people kept by recency (PresenceWatch), not in BTreeMap name order;
  - the poll list is deduplicated with a HashSet;
  - the chat list is published only when a badge or note changed.
- Other:
  - no deep copies of the conversation list per reload;
  - load_teams builds teams_json once;
  - team tags are fetched four at a time;
  - desktop.json is cached per path with write-through and read again when the file changes;
  - the MtmaHub timer runs only while the hub is shown.
- Timing logs: overview loaded, chat list shown/reloaded, presence poll applied.

Before and after, measured on testpc1 as ost-test1 (405 chats). Load from other agents made wall times noisy, so runs 4-6 alternated before and after:
- Cold start to chat list shown: median 71.9 s before, 39.3 s after. Interleaved pairs: 71.0 to 43.7, 77.6 to 39.3, 39.0 to 32.8.
- First publish (QML parse): 470-1730 ms before, 101-331 ms after.
- Push-triggered reload: median 3.5 s before, 1.7 s after. The part after the pages fell from 1.1-2.2 s to 0.3-0.5 s.
- Presence poll GUI work: 20-61 ms every minute before; 0 ms when nothing changed after. Whole-process idle CPU: 5.9-10.7 s per 2 min before, 6.3-6.6 s after (noise).

Tests:
- name_cache_tests (5), presence_watch tests (3), settings_cache_tests (1), plus the updated presence test.
- CI is green and Codex is clean at fc271e81.

Not verified live:
- 150 1:1 chats (the test tenant has few people);
- a start with an expired refresh token;
- the MtmaHub hub with other accounts signed in.
<!-- SECTION:FINAL_SUMMARY:END -->
