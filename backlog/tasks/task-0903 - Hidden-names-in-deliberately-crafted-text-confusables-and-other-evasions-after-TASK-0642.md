---
id: TASK-0903
title: >-
  Hidden names in deliberately crafted text: confusables and other evasions
  (after TASK-0642)
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-19T06:07:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of #425 (TASK-0642), per the coordinator (2026-12-19): name-in-text matching in the masking (across_html and the plain pass) is best-effort against deliberately crafted text. It finds a hidden name across tags and character references, invisible characters (Default_Ignorable_Code_Point), canonical and compatibility forms (NFKD) in any case (full case folding), text styled unseen (a transparent colour or one equal to its background, through the tags) and explicit bidi controls (removed, so text is drawn as stored). It does not yet handle confusables from other scripts (a Cyrillic А for a Latin A, Unicode TR39 skeletons), spacing and punctuation tricks between a name's letters, or other crafted evasions. Sender and roster identities (names beside an MRI, the roster, members, cards by identity) are the guaranteed part and stay so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hidden names are matched by their confusable skeletons (Unicode TR39), so a name written with look-alike letters from another script is masked
- [ ] #2 Spacing and punctuation tricks between a name's letters are handled or explicitly classed as out of scope with why
- [ ] #3 Tests cover each evasion handled
<!-- AC:END -->
