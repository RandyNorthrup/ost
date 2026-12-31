---
id: TASK-1387
title: Emoji have their names and search words in the app language
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-28T06:13:00Z'
labels:
  - enhancement
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST always loads Teams' emoji catalogue in English (load_catalog with "en-us", twice in desktop/src/backend.rs). In any other app language the names of all emoji but the six classic reactions are English, in tooltips, for a screen reader and in the picker, and the search and the : suggestions find only English words.

Teams (web build 26334, module 317926) loads <catalogue version>/<app language in lower case>.json and, when that isn't there, default.json, which is the English one. Its search runs over the loaded catalogue: ids, shortcuts and keywords. The app language changes only with a restart, in OST too, so nothing is loaded again while it runs.

Seen on the public CDN on 2026-12-28 for OST's catalogue version: 52 of the 71 languages asked for are there, among those missing Arabic (UAE), Swiss German, English for Canada and Australia, Malay, Maltese and Serbian. In German 1,548 of 1,660 names differ from English and the keywords of 1,659; the shortcuts are the same everywhere.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In German, the names in the picker, tooltips and accessible names are the German catalogue's
- [ ] #2 A language without a catalogue gets the default one, and the picker isn't empty
- [ ] #3 The picker's search and the : suggestions find an emoji by a word of the app language and still by its shortcut
- [ ] #4 The language is chosen in one place, and the cached catalogue of another language is never used
<!-- AC:END -->
