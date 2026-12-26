---
id: TASK-1171
title: An edited or resent message keeps its nested lists (the box's HTML export)
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-25T21:34:00Z'
updated_date: '2026-12-25T22:25:00Z'
labels:
  - compose
  - rich-text
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
MUST BE IN before the next feature release. Today an edit of a Teams message that holds a list inside a list loses the nesting, and the list is split into separate lists, even when the list wasn't touched.

Measured (2026-12-25, a probe on GitHub running the box's own import and export: QTextCursor::insertHtml as an edit's setHtml does, then the editor's HTML export):
- `<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>` is read in as a:1, b:2, c:1 (the import keeps the depth) and written out as `<ul><li>a</li></ul><ul><li>b</li></ul><ul><li>c</li></ul>`.
- `<ol><li>one<ol><li>two</li></ol></li></ol>` is written out as `<ol><li>one</li></ol><ol><li>two</li></ol>`: the numbering starts again.
The export (richtext.cpp, the QTextList loop) writes each QTextList as a flat list of its own and drops the indent the import kept.

Step 1, the export: nested lists written as nested `<ul>`/`<ol>` from the indent the import kept; one list stays one list; an `<ol>` keeps its numbering (its start too, when Teams sends one). Round trip through every way out: send, edit, a draft kept and brought back, a scheduled message, forward and quote. (Step 2, Tab and Shift+Tab in a list item and the indent buttons, is a task of its own that builds on this one.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The export writes nested lists as nested <ul>/<ol> from the indent the import kept; one list stays one list; an <ol> keeps its numbering, and its start when Teams sends one
- [ ] #2 The same structure comes back through every way out: send, edit, a draft kept and brought back, a scheduled message, forward and quote
- [ ] #3 A test with a table of Teams' own HTML shapes in and the same structure out: ul in ol, three levels, a list item with two paragraphs, a table cell with a list; drilled red
<!-- AC:END -->
