---
id: TASK-1171
title: >-
  Tab in a list item nests it under the one before, Shift+Tab takes it back, as
  Teams' editor does (nested lists in the box, the message and the draft)
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-25T21:34:00Z'
labels:
  - compose
  - rich-text
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
MUST BE IN before the next feature release. Today an edit of a Teams message that holds a list inside a list loses the nesting, and the list is split into separate lists, even when the list wasn't touched; so step 1 goes first, alone, as its own small PR.

Measured (2026-12-25, a probe on GitHub running the box's own import and export: QTextCursor::insertHtml as an edit's setHtml does, then the editor's HTML export):
- `<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>` is read in as a:1, b:2, c:1 (the import keeps the depth) and written out as `<ul><li>a</li></ul><ul><li>b</li></ul><ul><li>c</li></ul>`.
- `<ol><li>one<ol><li>two</li></ol></li></ol>` is written out as `<ol><li>one</li></ol><ol><li>two</li></ol>`: the numbering starts again.
The export (richtext.cpp, the QTextList loop) writes each QTextList as a flat list of its own and drops the indent the import kept.

Teams' editor (compose2, testpc1, 2026-12-25): Tab in a list item nests it under the item before, Shift+Tab takes it back. OST's box leaves for the toolbar instead (no keyboard trap, which stays so until step 2).

Step 1, the export (its own PR, first): nested lists written as nested `<ul>`/`<ol>` from the indent the import kept; one list stays one list; an `<ol>` keeps its numbering (its start too, when Teams sends one). Round trip through every way out: send, edit, a draft kept and brought back, a scheduled message, forward and quote.

Step 2, the keys and the bar: Tab in a list item nests it under the one before, Shift+Tab takes it back, as Teams' editor does, in the box, the message and the draft. Edges: an item nests only when it has a previous sibling; Shift+Tab at depth 1 leaves the box and keeps the list; no keyboard trap anywhere (F6, and Escape then Tab, still leave). The format bar's Increase/Decrease indent acts on the item the caret is in, not the whole list as today (richtext.cpp's indent op sets the whole QTextList's indent).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Step 1 (its own PR, first): the export writes nested lists as nested <ul>/<ol> from the indent the import kept; one list stays one list; an <ol> keeps its numbering, and its start when Teams sends one
- [ ] #2 Step 1: the same structure comes back through every way out: send, edit, a draft kept and brought back, a scheduled message, forward and quote
- [ ] #3 Step 1: a test with a table of Teams' own HTML shapes in and the same structure out: ul in ol, three levels, a list item with two paragraphs, a table cell with a list; drilled red
- [ ] #4 Step 2: Tab in a list item with a previous sibling nests it under that one; Shift+Tab takes it back a level; Shift+Tab at depth 1 leaves the box and keeps the list; Tab in a first item leaves as today
- [ ] #5 Step 2: no keyboard trap from a list item at any depth: F6, and Escape then Tab, leave the box
- [ ] #6 Step 2: the format bar's Increase/Decrease indent act on the item the caret is in, as Teams' do, not on the whole list
- [ ] #7 Step 2: measured against Teams on a test PC (Tab, Shift+Tab, the indent buttons), the readings in the notes
<!-- AC:END -->
