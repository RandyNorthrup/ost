---
id: TASK-1413
title: >-
  The low quotation mark stands on the word before it: OST's font places it too
  far left
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T13:55:00Z'
updated_date: '2026-12-28T13:55:00Z'
labels:
  - bug
  - desktop
  - i18n
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the running app in German and Polish (2026-12-28, a look without an account) a quotation opens with the mark on the word before it and a gap after it. It is OST's own font, OST Sans, used where Segoe UI isn't installed.

The font file stores a bounding box with each glyph, and a renderer moves the glyph so that this box begins at its side bearing. The low quotation mark (U+201E) is made of two commas, and its stored box covers only the second one, so the whole mark is moved left by the first one's width: 0.12 to 0.22 em, in all five weights. The box is wrong in Microsoft's Selawik 1.01, which OST Sans is made from. The ellipsis has the same kind of fault, but its box begins where it should, so nobody sees it.

16 of the app's 62 languages open a quotation with this mark: German, Polish, Czech, Slovak, Hungarian, Romanian, Bulgarian, Lithuanian, Estonian, Croatian, Bosnian, Serbian (both scripts), Macedonian, Georgian and Icelandic. People's own messages have it too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The low quotation mark stands at its place in all five weights of OST Sans, seen in Qt
- [x] #2 Nothing else in the fonts changes: every outline and every advance width is Selawik's as before
- [x] #3 A test finds a glyph whose stored box doesn't hold all of it, and one that isn't at its side bearing; red on the fonts before
- [x] #4 The font log, the notices and the font's version say what changed
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Compare every glyph's stored box with its outline, in Selawik and in OST Sans.
2. Correct the two boxes in build_ost_sans.py, only those bytes; build the five files.
3. Two checks in test_ost_sans.py, red on the fonts before; a picture from Qt before and after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built 2026-12-28. Of the 352 glyphs in each of the five files two had a box that doesn't fit their outline, the same two in Selawik: U+201E and the ellipsis (U+2026). build_ost_sans.py measures both in a second copy of the font and writes the eight bytes of each box; measuring them in the font itself would make fontTools write the glyphs anew.

- #1: the same German sentence drawn by Qt 6.10.2 with the fonts before and after, Regular at 14 and 28 px and Semibold at 28 px: the mark stood on the word before it and stands before its own word now. The other three weights are proven by the font's numbers (#3), not by a picture.
- #2: compared table by table with the files before: 4 bytes differ in the glyph table of each file (the mark's left edge, the ellipsis' right edge), the names say the new version, and the file's checksum follows. test_ost_sans.py compares every outline and advance width with Selawik's.
- #3: test_a_box_holds_all_of_its_glyph and test_a_glyph_stands_at_its_side_bearing. On the fonts before both fail ("39 != 360" for the mark in Regular); Selawik itself must have exactly these two wrong boxes, so a new upstream file that is right shows up too.
- #4: OST Sans 1.2 in the font's names, FONTLOG.txt, NOTICE.md and THIRD-PARTY-NOTICES.md.

Not looked at in the running app since the change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
German, Polish and 14 more languages show a quotation's opening mark at its place again: OST's font stored a wrong box for it, taken over from Selawik, and the mark was drawn on the word before it. OST Sans 1.2 corrects that box and the ellipsis'; nothing else in the fonts changes, and a test finds such a box.
<!-- SECTION:FINAL_SUMMARY:END -->
