---
id: TASK-0903
title: >-
  Hidden names in deliberately crafted text: confusables and other evasions
  (after TASK-0642)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T06:07:00Z'
updated_date: '2026-12-25T21:38:00Z'
labels:
  - security
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of #425 (TASK-0642), per the coordinator (2026-12-19): name-in-text matching in the masking (across_html and the plain pass) is best-effort against deliberately crafted text. It finds a hidden name across tags and character references, invisible characters (Default_Ignorable_Code_Point), canonical and compatibility forms (NFKD) in any case (full case folding), text styled unseen (a transparent colour or one equal to its background, through the tags) and explicit bidi controls (removed, so text is drawn as stored). It does not yet handle confusables from other scripts (a Cyrillic А for a Latin A, Unicode TR39 skeletons), spacing and punctuation tricks between a name's letters, or other crafted evasions. Sender and roster identities (names beside an MRI, the roster, members, cards by identity) are the guaranteed part and stay so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Hidden names are matched by their confusable skeletons (Unicode TR39), so a name written with look-alike letters from another script is masked
- [x] #2 Spacing and punctuation tricks between a name's letters are handled or explicitly classed as out of scope with why
- [x] #3 Tests cover each evasion handled
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Name-in-text matching in the masking now also finds:
- Look-alike letters from another script (AC #1): names and text are matched by their Unicode TR39 confusable skeletons (looks(): fold, then each non-ASCII character as the one it looks like, through the unicode-security crate (unicode-rs, MIT or Apache-2.0; rustc uses it for confusable identifiers), then folded again). A Cyrillic А or е in a hidden name is found. Text with such a letter, or a name with one, goes through the full pass (across_html), not the plain one.
- Letters spaced out (AC #2): three or more single letters or digits each separated by the same separator (space . - _ * · • / | + ~ ,), as in A.n.n L.e.e, A n n L e e, A-n-n, are closed up (close_spaced_letters, with one separator right after the last letter) and the name is looked for in the closed-up text too, with its words run together when the separator is a space (A n n L e e is AnnLee). Plain text with spaced letters takes the full pass.
- Out of scope, and why: ASCII look-alikes and digits for letters (4nn, L33: they would match ordinary text), mixed or doubled separators between letters, a name of fewer than three letters spaced out, part of a name, and a name drawn in an image or emoji. These either match ordinary text far too often or can't be read from the text. Sender and roster identities stay the guaranteed part.
- Tests (AC #3): a_name_in_look_alike_letters_is_masked (text and HTML, and what stays) and a_name_with_its_letters_spaced_out_is_masked (five spaced forms, four kept texts, HTML across tags). The dependency audit (cargo deny: advisories, licenses, sources) passes with unicode-security, unicode-script, unicode-normalization and tinyvec, all MIT, Apache-2.0, Zlib or Unicode-3.0, and the third-party notices are regenerated.
<!-- SECTION:FINAL_SUMMARY:END -->
