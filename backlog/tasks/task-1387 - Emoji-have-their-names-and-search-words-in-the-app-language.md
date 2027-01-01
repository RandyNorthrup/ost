---
id: TASK-1387
title: Emoji have their names and search words in the app language
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T06:13:00Z'
updated_date: '2026-12-28T14:11:00Z'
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
- [x] #1 In German, the names in the picker, tooltips and accessible names are the German catalogue's
- [x] #2 A language without a catalogue gets the default one, and the picker isn't empty
- [x] #3 The picker's search and the : suggestions find an emoji by a word of the app language and still by its shortcut
- [x] #4 The language is chosen in one place, and the cached catalogue of another language is never used
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read which language Teams asks for and what it does when it has none.
2. load_catalog takes the language OST's texts are in; the default catalogue after a 404; one kept file per language.
3. Search words compared without capitals and stray spaces.
4. Tests with a stand-in for the download, drills, and the real app with made-up catalogues.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
load_catalog no longer takes a language. It asks teams_cli::i18n::locale(), the language OST's texts are in, once and for both callers in backend.rs. Without a catalogue in that language (Teams' server says 404) it takes Teams' default.json, as Teams does, and keeps it as that language's. Offline, or with the server at fault, it takes nothing and tries again with the next name asked for.

Seen on 2026-12-28 in a cloud run at the code of this change (Qt 6.10.2): 7,130 Rust tests, 326 QML files and 885 Node tests passed, format and both clippys clean. Then the real app, without an account or network, with made-up catalogues in its cache whose names say which file they come from, on this code and on the code before.

- #1: in German the app's catalogue has the German file's heading and names, and a screen reader's names of a notification's reactions are that file's (read over the accessibility bus). Before, both were the English file's. In the picker the accessible names are tested in tst_emoji_panel_keys (test_words_of_the_app_language); its tooltip shows the same field (EmojiPanel.qml, description), read in the code, not looked at.
- #2: in Malay, which has none, the app takes the default file and the picker's list is there. Asking for the language first and the default one after a refusal is tested in the_catalogue_is_in_the_app_language_else_the_default_one, with a stand-in for the download. Of OST's 63 languages 12 have no catalogue of their own today: af, bs-latn, ca-valencia, fa, km, lo, ms, mt, sq, sr-cyrl, sr-latn and uz-latn.
- #3: in German a word of the German file finds its emoji after the colon, one with a capital and a leading space too, as the real files have them (in German 10,864 of 15,111 words have capitals). The shortcut still finds it. Before, neither word was found. The picker's search is tested in tst_emoji_panel_keys.
- #4: the language is chosen in load_catalog only. Each language has a cache file of its own, and with files of other languages lying beside it the app took its own language's in German and in English, and the default one in Malay.

Changed after a review (#1280): the default file used to be kept under a name of its own, and offline it stood in for a language that has a catalogue, until the next start. a_failed_catalogue_is_asked_for_again tests it. The other side of it: when Teams adds a catalogue for a language that had none, OST takes it with the next ASSET_VERSION (emoticons.rs, part of the file's address and of the kept file's name), not before. The app hasn't been run again since; what #2 says of Malay was seen with the default file kept under its own name.

Drills on the code before that change, each seen red in the tests named for it and in no other: search words compared as written, no default file, the default file taken while offline too, one cache file for all languages.

Not seen: the real German catalogue in the running app. Its names and words were counted from the file on Teams' public server.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Emoji have their names, tooltips, picker headings and search words in the app language, for a screen reader too. A language Teams has none for (12 of 63) gets Teams' default file, which is English. Without a network nothing is settled: the next name asked for tries again.
<!-- SECTION:FINAL_SUMMARY:END -->
