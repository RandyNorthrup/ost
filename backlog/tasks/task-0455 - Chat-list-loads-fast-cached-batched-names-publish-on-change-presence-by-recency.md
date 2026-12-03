---
id: TASK-0455
title: >-
  Chat list loads fast: cached batched names, publish on change, presence by
  recency
status: In Progress
assignee:
  - '@claude-chatlist'
created_date: '2026-12-03T01:48:00Z'
updated_date: '2026-12-03T01:48:00Z'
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
- [ ] #1 A chat-list reload resolves 1:1 chat names from the name caches first and looks up the misses in batches, not one request per chat
- [ ] #2 Failed name lookups are cached for a while (chat list and messages' person names) instead of being retried on every reload or page
- [ ] #3 chats_json is published only when its text changes, and the presence poll republishes only when presence or notes changed
- [ ] #4 QML parses the chat list once per change in a shared store instead of in each binding
- [ ] #5 The presence poll sends batches of at most about 200 people concurrently, keeps the most recently asked-for people, and dedups case-insensitively in linear time
- [ ] #6 Settings are read from desktop.json once and kept in memory with write-through; the MtmaHub timer runs only while the hub is shown
- [ ] #7 Chat-list reload avoids deep copies of the conversation list; load_teams no longer round-trips teams_json; team tags are fetched concurrently
- [ ] #8 Unit tests cover the name caches and the presence recency fix
- [ ] #9 Before and after timings on a test PC (cold start to chat list, a push-triggered reload, presence-poll CPU; three runs each) are recorded in the notes
<!-- AC:END -->
