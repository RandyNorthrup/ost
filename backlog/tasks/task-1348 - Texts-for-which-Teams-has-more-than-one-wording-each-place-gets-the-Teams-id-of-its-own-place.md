---
id: TASK-1348
title: >-
  Texts for which Teams has more than one wording: each place gets the Teams id
  of its own place
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T20:35:00Z'
updated_date: '2026-12-27T20:56:00Z'
labels:
  - desktop
  - bug
  - qml
  - rust
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams often has several string ids with the same English text whose translations differ. OST gives one id to a text (its English and its second argument), so every place that shows the text gets the same translation. Where Teams uses two ids for two places, one of them reads wrong in other languages, or the text has no id yet and stays English.

Found in TASK-1346 by reading Teams' own code for 157 such texts: 100 have one right id. 57 have none yet and stay in tools/lint/text-ids-baseline.txt: 45 stand at two or more places that need different ids, 12 aren't settled by the code.

The rows ids.json already had were partly chosen by a rule of l10n.py, not by looking at the place. The same kind of rule was wrong for 33 of 89 texts in TASK-1346, so some of these rows can be wrong too. Nobody has checked them.

An id is right when Teams' code asks for it at the place that OST's text stands for. Teams' translations stay out of the repository and out of pull requests; ids and OST's own English may be named.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The 45 texts whose places need different ids have a second argument in QML or Rust and a row per place in ids.json; they are out of the lint's baseline
- [ ] #2 Each of the other 12 undecided texts has its id, or is named in the notes with the reason why it has none
- [ ] #3 The rows ids.json had before TASK-1346 whose English has several ids in Teams are counted, and each is compared with the id Teams' code asks for at that place
- [ ] #4 The wrong ones among them are corrected, with the old and the new id in the notes
<!-- AC:END -->
