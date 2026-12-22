---
id: TASK-0945
title: >-
  Search: the title bar's search box keeps the query on the results page, as
  Teams (found in TASK-0671)
status: To Do
assignee: []
created_date: '2026-12-22T00:11:00Z'
labels:
  - search
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0671's side by side on 2026-12-21 (Teams desktop 26334 on testpc1, ost-test1, 984 x 780; testinfra/search671/out2/*/teams-all.png).

On the search results page, Teams keeps the query in the title bar's search box: "ost" with its clear (x) button, in Light, Dark and High contrast. OST shows the box empty, with its "Search (Ctrl+E)" placeholder.

Not measured yet: whether Teams still shows the query after you leave the results page (Chat in the app bar) and after you come back with the title bar's Back. testinfra/search671/teams_search_query.mjs reads all three points over CDP and leaves Teams on Chat with the box cleared. Its slot on 2026-12-21 15:00 UTC ran out of time before that step: the build copy took 4 min.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On the results page, OST's title-bar search box shows the query and its clear button, as Teams does, in Light, Dark and High contrast
- [ ] #2 Teams' behaviour after leaving the results page and after coming back with Back is measured (teams_search_query.mjs), and OST matches it
- [ ] #3 Clearing the box (its button or by hand) behaves as Teams' does
<!-- AC:END -->
