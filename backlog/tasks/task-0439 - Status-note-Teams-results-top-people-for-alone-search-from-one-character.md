---
id: TASK-0439
title: >-
  Status note: Teams' @ results (top people for @ alone, search from one
  character)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-02T05:41:00Z'
updated_date: '2026-12-02T07:18:00Z'
labels:
  - status
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26304's status-note editor (async-entry `rC`, `status_note_editor_placeholder`) answers "@" alone with the top-N people (`zeroStateSuggestions`, 14 for ost-test1 on winpc) and searches from the first character (`searchPeoplePickerSuggestionsInSubstrate`, statusNote): "@o" lists 13 people, "@ost t" OST Test 2, OST Test 3 and OST Test Room.

Built so far: the editor follows Teams' @ query rule and shows its list only while people match (TASK-0437, `qml/mention_query.mjs`). It searches only from two characters (`backend.searchPeopleWithMe`) and has no top-N list; OST has Teams' top-N people elsewhere (`api::search::zero_state_people`).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Typing "@" alone in Set status message lists the same top people Teams lists for that account
- [ ] #2 One typed character searches people, as in Teams, checked side by side on winpc
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's status-note provider (async-entry rC) and capture its requests on winpc.
2. Backend: note_mention_people: top-N people for "@" alone (zero_state_mentions), else searchV2 source=statusNote with the query as typed.
3. TitleBar: ask on every key, list every person, place a tall list below the caret line with scrolling.
4. Side by side with Teams on winpc (ost-test1), PR, CI, Codex.
<!-- SECTION:PLAN:END -->
