---
id: TASK-1346
title: >-
  In other app languages 866 texts stay English although Teams has them: the
  list of Teams' text ids is out of date
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T20:04:00Z'
updated_date: '2026-12-27T20:23:00Z'
labels:
  - desktop
  - bug
  - lint
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST shows a text in the app language only when desktop/i18n/ids.json gives it a Teams string id. Texts Teams has no wording for are listed in desktop/i18n/untranslated.txt. Many texts added since stand in neither list, so they stay English in every other language and nobody notices.

Counted on 2026-12-27 at 89eff4106 with l10n.py's own reader and matching, against Teams 26334.1703's English texts:
- 7,780 texts in OST (QML and Rust), 5,927 with an id, 582 listed as untranslated.
- 1,282 in neither list. For 866 of them Teams 26334 has the English text, for 411 it has none, 5 name an id that isn't in that build.
- Most of the 866: ChatList 52, ComposeBox 46, SettingsView 46, CallWindow 43, AudioTestDialog 42, PaPane 30.
- 43 entries of ids.json belong to no text any more.

Not known yet: whether each of the 866 is translated; which id is right where one English text has several; whether all these ids exist in the build the app loads its translations from (teams_resources.json names 26304, not 26334). A wrong id is worse than English.

Rust texts that reach tr() through a variable (settings_search.rs, for one) are not seen by l10n.py's reader and are not in these numbers.

Order: first a lint check, so that no new text is missed; then the two points about the ids on paper; then the missing ids are added, without changing one that is there (decided 2026-12-27: a full `l10n.py gen` would take another id for 44 texts that have one).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A lint check in CI fails for a text that is in neither ids.json nor untranslated.txt; the texts missing today are named one by one in a baseline that can only shrink; tests cover it and it was seen red
- [ ] #2 Written in the notes: which Teams build the app reads its texts from, and how many of the ids found exist there
- [ ] #3 Written in the notes: the rule for choosing between several ids of one English text, how many texts have several, and the list of those the rule can't decide; none of these is guessed
- [ ] #4 Pages in German and in one right-to-left language are looked at in the running app
- [ ] #5 Rust texts that reach tr() through a variable are counted and are in one of the lists
- [ ] #6 Written in the notes, id by id: what becomes of the 8 ids of ids.json that Teams 26304 (the build the app reads) lacks, and of the 14 texts whose id is gone or reads differently in German in 26334
- [ ] #7 The texts Teams' main tables have no wording for (410 on 2026-12-27) are searched once in Teams' other bundles (OneDrive, Loop, the recorder), counted and listed
- [ ] #8 The missing texts that have a Teams id settled by the rule or by Teams' own code are in ids.json, no id that was there is changed and the build the app reads stays the same; the baseline names only the texts left undecided
<!-- AC:END -->
