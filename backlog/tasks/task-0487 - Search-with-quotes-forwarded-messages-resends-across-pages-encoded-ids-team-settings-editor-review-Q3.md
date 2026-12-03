---
id: TASK-0487
title: >-
  Search with quotes, forwarded messages, resends across pages, encoded ids,
  team settings editor (review Q3)
status: In Progress
assignee:
  - '@claude-q3'
created_date: '2026-12-03T11:42:00Z'
updated_date: '2026-12-03T11:42:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review batch Q3 (overall-verified batch 5): H2 search bodies broke on a query ending in a quote (dangling backslash, every tab 0 results) and substituted {TZ} inside queries; M9a a forward without its own note dropped its reactions, cards and media; M9b merge_pages kept a retried send twice when its copies fell on different pages; M9c chat/thread/message ids went into chat-service URL paths unencoded; M9g with_space_setting's hand-rolled JSON editor corrupted settings whose strings held , or }.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A search for a query with trailing or embedded quotes, backslashes or {TZ} sends the query exactly as typed on every tab
- [ ] #2 A forwarded message without a note keeps its reactions, cards and media
- [ ] #3 A retried send whose copies are on different pages shows once after older pages load
- [ ] #4 Chat, thread and message ids are percent-encoded in messages.rs URL paths
- [ ] #5 Team settings edits keep every other setting intact when strings contain , } or quotes
- [ ] #6 Unit tests cover each case; search checked live on linuxlt with a test account
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. search.rs: parse template, fill placeholders structurally in one pass
2. messages.rs: drop forward early return; drop_resends in merge_pages; encode ids in paths
3. channels.rs: JSON-aware with_space_setting
4. Unit tests; live search check on linuxlt
<!-- SECTION:PLAN:END -->
