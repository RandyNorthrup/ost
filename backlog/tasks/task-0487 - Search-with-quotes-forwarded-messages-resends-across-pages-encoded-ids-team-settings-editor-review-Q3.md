---
id: TASK-0487
title: >-
  Search with quotes, forwarded messages, resends across pages, encoded ids,
  team settings editor (review Q3)
status: Done
assignee:
  - '@claude-q3'
created_date: '2026-12-03T11:42:00Z'
updated_date: '2026-12-03T13:35:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review batch Q3 (overall-verified batch 5): H2 search bodies broke on a query ending in a quote (dangling backslash, every tab 0 results) and substituted {TZ} inside queries; M9a a forward without its own note dropped its reactions, cards and media; M9b merge_pages kept a retried send twice when its copies fell on different pages; M9c chat/thread/message ids went into chat-service URL paths unencoded; M9g with_space_setting's hand-rolled JSON editor corrupted settings whose strings held , or }.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A search for a query with trailing or embedded quotes, backslashes or {TZ} sends the query exactly as typed on every tab
- [x] #2 A forwarded message without a note keeps its reactions, cards and media
- [x] #3 A retried send whose copies are on different pages shows once after older pages load
- [x] #4 Chat, thread and message ids are percent-encoded in messages.rs URL paths
- [x] #5 Team settings edits keep every other setting intact when strings contain , } or quotes
- [x] #6 Unit tests cover each case; search checked live on linuxlt with a test account
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. search.rs: parse template, fill placeholders structurally in one pass
2. messages.rs: drop forward early return; drop_resends in merge_pages; encode ids in paths
3. channels.rs: JSON-aware with_space_setting
4. Unit tests; live search check on linuxlt
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- H2: bodies() now parses the Teams request template first and fills {QUERY}/{TZ}/{WINTZ} inside its string values in one pass (fill_placeholders); the keywords never pass through JSON text.
- M9a: removed view_of's early return for a forward with no note; such a message goes through the normal path (reactions, cards, media, edits, URL preview kept) and is not dropped as empty.
- M9b: merge_pages runs drop_resends after sorting.
- M9c (PARTLY in the review): every chat, thread, message and cross-post id put into a URL path in messages.rs is encoded with encode_component (encodeURIComponent). Other files (activity.rs, msgactions.rs, chat.rs, tabs.rs and others) have the same pattern but were outside the cited lines; left for the URL helper unification.
- M9g (PARTLY): with_space_setting walks the JSON with serde_json (each value's span from a streaming deserializer), keeping order and everything else byte for byte; a missing section is added; invalid JSON is an error.
- Tests: search (trailing and embedded quotes, backslashes, {TZ}, one-pass fill), review_m9_tests (forward reactions, resends across pages, id encoding), team_settings_change_in_place (strings with , } and quotes, nested values). All pass on GitHub Actions (api:: tests, 775 passed).
- Live (linuxlt, OST Test 3, harness build of this branch): the search page with the quoted phrase "OST test" returns results: All 5 messages, 3 files, 5 meetings, 3 people; Messages 25 of 273; Files 25. Before the fix every tab was 0. The harness stalls after a few tabs on the overloaded linuxlt (load 15-18) in both quoted and unquoted runs, so unrelated.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
PR #187. Search: a query with quotes, backslashes or {TZ} is sent exactly as typed on every tab (template parsed first, placeholders filled in one pass). Messages: a forward without a note keeps its reactions, cards and media; resends are dropped across pages; ids are encoded in messages.rs URL paths. Team settings edits are JSON-aware. Unit tests for each; quoted search checked live on linuxlt (OST Test 3).
<!-- SECTION:FINAL_SUMMARY:END -->
