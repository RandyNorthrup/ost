---
id: TASK-0439
title: >-
  Status note: Teams' @ results (top people for @ alone, search from one
  character)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T05:41:00Z'
updated_date: '2026-12-02T07:55:00Z'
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
- [x] #1 Typing "@" alone in Set status message lists the same top people Teams lists for that account
- [x] #2 One typed character searches people, as in Teams, checked side by side on winpc
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's status-note provider (async-entry rC) and capture its requests on winpc.
2. Backend: note_mention_people: top-N people for "@" alone (zero_state_mentions), else searchV2 source=statusNote with the query as typed.
3. TitleBar: ask on every key, list every person, place a tall list below the caret line with scrolling.
4. Side by side with Teams on winpc (ost-test1), PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304's status-note provider (async-entry `rC`): the query is "@" and what follows it (479012 `Pu`: first no-break space a space). "@" alone (length 1) asks the worker's `zeroStateSuggestions` (ranks 1 to 20 of the top-N store, `getTopNSuggestions("", 20)`), anything longer `searchPeoplePickerSuggestionsInSubstrate` with the statusNote scenario.
- Captured on winpc over CDP (the web worker's requests; nothing saved): the search is `POST {mt}/beta/users/searchV2?includeDLs=false&enableGuest=true&includeBots=true&includeEDUsers=true&skypeTeamsInfo=true&source=statusNote` with the typed text, "@" included, as the body ("@o"). "@" lists 14 people for ost-test1 (OST Test 1 under its own name, with its address); "@o" 13; "@ost t" OST Test 2, OST Test 3, OST Test Room.
- The top-N store's 7th place, OST Test Room (PeopleSubtype Room), isn't among Teams' 14: Teams keeps the people among the first 20 places, rooms left out.
- Placement: with the editor near the window top, the 14-row list goes below the caret line, its right edge at the caret, as tall as the window allows (530 in a 1280 x 680 window), and scrolls.
- OST: `backend.noteMentionPeople` (note_people_json) asks on every key: `api::search::zero_state_mentions` for "@", `api::contacts::status_note_people` (searchV2 statusNote) otherwise; a personal account keeps the directory search from two characters. TitleBar shows the newest answer to a query asked since the page opened, every person in it, in a ListView that scrolls, below the caret when it doesn't fit above.
- Side by side (OST harness build as ost-test1, spatest on testpc1, `--note-query-test`): "@" lists the same 14 people in Teams' order; "@o" the same 13; "@ost t" … "@ost test 3" OST Test 2, OST Test 3, OST Test Room; "…3 x" closes. A screenshot showed the 14-row list below the caret line, scrolling, as in Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The status-note editor's @ list now gives Teams' results: the top people for "@" alone and Teams' own people search from the first character.

**Teams' rule** (async-entry `rC`, and its requests captured on winpc):
- "@" alone lists the people among the top-N list's first 20 places (`zeroStateSuggestions`), rooms left out. You are listed under your own name.
- Anything longer is `POST {mt}/beta/users/searchV2?…&source=statusNote`, with the text as typed ("@o") as the body. Every person it answers is listed.
- A list too tall to fit above the caret goes below the caret line, as tall as the window allows, and scrolls.

**Changes**
- New `backend.noteMentionPeople` / `notePeopleJson`, using `api::search::zero_state_mentions` and `api::contacts::status_note_people`. A personal account's note keeps its old directory search.
- TitleBar asks on every key, shows every person in a scrolling list, and only shows answers to queries asked since the page opened.
- Rust test for the top-N rows (first 20 places, no rooms, addresses). Spec presence.md updated.

**Checked side by side** (ost-test1 in OST on testpc1, Teams on winpc):
- "@": the same 14 people, in Teams' order.
- "@o": the same 13.
- "@ost t" to "@ost test 3": OST Test 2, OST Test 3 and OST Test Room. "…3 x" closes the list.
<!-- SECTION:FINAL_SUMMARY:END -->
