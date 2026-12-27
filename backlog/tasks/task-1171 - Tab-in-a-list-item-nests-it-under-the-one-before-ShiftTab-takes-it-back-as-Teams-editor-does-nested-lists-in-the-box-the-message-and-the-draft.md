---
id: TASK-1171
title: An edited or resent message keeps its nested lists (the box's HTML export)
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-25T21:34:00Z'
updated_date: '2026-12-26T13:47:00Z'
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
- [x] #1 The export writes nested lists as nested <ul>/<ol> from the indent the import kept; one list stays one list; an <ol> keeps its numbering, and its start when Teams sends one
- [ ] #2 The same structure comes back through every way out: send, edit, a draft kept and brought back, a scheduled message, forward and quote
- [ ] #3 A test with a table of Teams' own HTML shapes in and the same structure out: ul in ol, three levels, a list item with two paragraphs, a table cell with a list; drilled red
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams, compose5 (test-infra, testpc1, Teams 26334, 2026-12-26 10:14 UTC, OST Test 1 in the 1:1 with OST Test 3, a 3-item list set in the box with the format bar open; for the keys' step after this one):
- Tab in item 1 (nothing before it) leaves the box for the bar's Hide Formatting options; Tab in item 2 or 3 nests it under the item before (depth 2) and the keyboard stays; Tab again in the first item of that nested list leaves the box.
- Shift+Tab in item 2 at depth 1 keeps the keyboard in the box and takes the item out of the list (a paragraph): it does not leave the box.
- Increase indent / Decrease indent on item 2 nest it and take it back (that item alone); the keyboard stays in the box.
- F6 from a list item goes to Search (OST's F6 does the same: the box is its last section).
- Escape in a list item opens Teams' Discard draft dialog (Close | Cancel | Discard), focus on Close. Teams' bundle (useEscDiscardDraft, chat-app): Escape in a box with a new message or an edit asks to discard it (skipped when nothing changed, behind a flag), whatever the caret is in; with neither, it moves the keyboard to the left rail. Not a list behaviour. OST's box has no such Escape: with no picker open the key isn't taken, and nothing happens.
- OST at e6602ddbf (this task's head, keys unchanged from main): Tab and Shift+Tab leave the box in every list item; the indent buttons indent the whole list the caret is in, not the item.

Built so far (#1058, fdeadd245): #1. The box's export (richtext.cpp's ListWriter) writes a list inside a list item inside that <li>, one QTextList as one <ul>/<ol>, and an <ol> with its numbering and its start; the import keeps each list's depth and start, the draft's blocks carry them (compose_blocks), and the sent HTML keeps <ol start> (messages.rs). Test: rich_text::tests::nested_lists_keep_their_structure_every_way_out (run by exported_code_blocks) takes Teams' own shapes (ul in ul, ol in ol, ul in ol, three levels, ol with start 3, a list, a paragraph and a list, a list in a table cell) through the edit, the send and the draft; drilled red three ways (the list writer at depth 1, the draft's indent dropped, the <ol> start dropped), each at its own line.
#2 stays open: the edit, the send and the draft are tested. A scheduled message takes the same export (exportHtml) and a quote sends the exported body after its quote prefix (backend_chat.rs, quote_html + content), but no test shows either yet; a forward sends the server's copy of the message, not the box's export, and has no test here either.
#3 stays open for the list item with two paragraphs, and text after a nested list in the same item: they still leave the box as Qt splits them (a list, an indented paragraph, a list), as on main; that is a task of its own.
<!-- SECTION:NOTES:END -->
