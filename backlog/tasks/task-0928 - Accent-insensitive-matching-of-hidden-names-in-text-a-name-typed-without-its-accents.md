---
id: TASK-0928
title: >-
  Accent-insensitive matching of hidden names in text (a name typed without its
  accents)
status: Done
assignee:
  - '@lander-agent'
created_date: '2026-12-20T20:11:00Z'
updated_date: '2026-12-31T21:35:00Z'
labels:
  - meetings
  - chat
  - privacy
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A hidden name with accents is not masked when written without them: a hidden "Zoë Lee" typed "Zoe Lee" stays as it is in a hidden-name meeting's chat, on main (the masking's fold keeps combining marks: NFKD with the marks) and with TASK-0903's look-alike matching. People often drop accents when typing a name, so it is a real path for a hidden name to show. Consider matching with combining marks stripped, in both of TASK-0903's readings (looks and looks_cased) and in the plain pass, so "Zoe Lee", "Zoë Lee" and "Zoe\u0308 Lee" all mask a hidden "Zoë Lee" (and a hidden "Zoe Lee" whether written with accents or not). The risk is false positives: names and words that differ only in accents ("Rene" and "René" are the same person; "resume" and "résumé" are words). Measure it on the masking test corpus and on a sample of ordinary multilingual chat text before deciding, and time it as TASK-0903's masking was timed (release, alternating with main, median of four: a ~300-character message plain and HTML, accented and Cyrillic messages, and a 200-message history).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A hidden name written without its accents (or with different ones) is masked, in plain text and HTML, through both readings and the plain pass, with tests
- [x] #2 The false-positive rate is measured on the masking test corpus and a multilingual chat sample, and recorded here with the decision
- [x] #3 Timed against main like TASK-0903 (release, alternating, median of four, ASCII, accented, Cyrillic, plain and HTML, 200-message history): within noise, or the cost explained and accepted
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built in #1287. Both readings of a text and the plain pass leave out the marks people leave out of names: accents, a letter's stroke (Ø, Ł, Đ, ð), Arabic and Hebrew points, the dot under a Hindi letter; in plain text, in HTML, across its tags, in a mention. A mark that makes another letter and is always written stays (a kana's voicing, an Indic nasal or vowel sign, a Thai vowel or tone, the dots of an Arabic letter). A name of one accented letter ("É", "Ø", "Ð") is looked for only as it is written. Names shown because the roster shows them are still compared with their accents: a longer shown name keeps a hidden one inside it only where it is written as it is, but for case, so beside a shown "Zoe Lee Smith" the text "Zoë Lee Smith" loses the hidden "Zoë Lee".

#1: 12 new tests (backend_identity_mask_accent_tests.rs and backend_identity_mask_tests.rs); three older ones expected an accent to keep a name and now expect the opposite. The change taken out, six single places broken, and the old rule for longer shown names in either pass are red exactly where expected.

#2: the sample is part of the tests: 60 everyday messages in 17 languages, 529 words, and 24 hidden names. Every name is found without its accents, and none of them in the messages. 44 of the 529 words read like another word of the sample once accents are left out, so a person whose whole name is one everyday word is also masked where the word differs only in accents. Decided: that is accepted, a hidden name that shows is worse than a word masked too often; only the one-letter name keeps its accent.

#3, release builds in turn with main, median of eight each (main, then this): a plain message 21.1 and 9.1 µs, one in HTML 144 and 85 µs, a history of 200 16.8 and 9.4 ms, that history in a meeting with 120 hidden names 672 and 88 ms (2,535 and 331 ms in HTML), a message with accents 97 and 83 µs. One in Cyrillic is slower as plain text, 111 and 122 µs, accepted (in HTML 246 and 229).

Not matched: a name written out in other letters (oe for ö, aa for å, th for þ). A Greek θ reads as ο.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A hidden name written without its accents, or with others, is masked too: in plain text, in HTML, across tags and in a mention (#1287). A name of one accented letter is looked for only as it is written. On the sample every one of the 24 hidden names is found without its accents, and none of them in the messages; 44 of its 529 words read like another word without accents, which is accepted. Masking takes less time than before but for plain text in Cyrillic (122 instead of 111 µs a message), accepted too.
<!-- SECTION:FINAL_SUMMARY:END -->
