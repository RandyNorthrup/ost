---
id: TASK-0928
title: >-
  Accent-insensitive matching of hidden names in text (a name typed without its
  accents)
status: To Do
assignee: []
created_date: '2026-12-20T20:11:00Z'
updated_date: '2026-12-25T19:40:00Z'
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
- [ ] #1 A hidden name written without its accents (or with different ones) is masked, in plain text and HTML, through both readings and the plain pass, with tests
- [ ] #2 The false-positive rate is measured on the masking test corpus and a multilingual chat sample, and recorded here with the decision
- [ ] #3 Timed against main like TASK-0903 (release, alternating, median of four, ASCII, accented, Cyrillic, plain and HTML, 200-message history): within noise, or the cost explained and accepted
<!-- AC:END -->
