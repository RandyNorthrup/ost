---
id: TASK-1180
title: >-
  An edited message with a table goes out with one empty line after it, as Teams
  sends it
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-26T01:14:00Z'
updated_date: '2026-12-27T04:23:00Z'
labels:
  - compose
  - rich-text
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Each edit of a message with a table adds one more empty line after the table, so a table edited three times goes out with four empty lines below it where Teams sends one.

Teams sends a table alone as `<p>&nbsp;</p><table><tbody>…</tbody></table><p>&nbsp;</p>`: one empty paragraph before and one after (docs/spec/messages-and-composer.md, the tables part).

Measured (2026-12-26, a probe on GitHub running the box's own import and export, as an edit's setHtml and its HTML export do, then the send's `teams_html_with_media`; empty paragraphs counted):
- A table alone, as Teams sends it (2 empty): after edit 1 it goes out with 3 (1 before, 2 after), after edit 2 with 4, after edit 3 with 5. The send adds nothing; the growth is in the box's export.
- `<p>a</p><table>…</table><p>b</p>` (no empty paragraph): after edit 1 one empty paragraph sits between the table and `b`, after edit 2 two, after edit 3 three.
- A draft of the same table (the draft's own export) stays at 2 every round.

Found while building TASK-1171 (its table-in-a-list shape).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A table alone, as Teams sends it, put through the box's import and export (an edit, then the send) three times in a row goes out each time exactly as Teams sends it: one empty paragraph before the table and one after
- [x] #2 A table between two paragraphs gains no empty paragraph over three edits in a row
- [x] #3 A draft with a table keeps today's shape (one empty paragraph before and one after)
- [x] #4 A test runs both shapes through three rounds on the Qt thread (with the box's other export tests) and goes red with the fix taken out
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An edited message with a table no longer gains an empty line below the table at each edit.

Qt's HTML import, which puts an edited message in the box, keeps the empty block insertTable() makes after a table and starts what follows in one more; the export wrote that block as an empty line. RichText's new "imported" step, which ComposeBox asks for right after each Qt import (setHtml, insertHtmlAt), takes out only that block (no text at all, right after a table), and leaves it where Qt needs one (before another table, at the end of the document or of a cell). It is in the import's undo step.

Tests: a_table_gains_no_empty_line_however_often_it_is_edited runs 15 shapes through three rounds of edit and send, edit with an undo and a redo, and draft; tst_compose_edit_draft.qml checks the import step is asked for over what was put in. Cloud run on 9068301f6: clippy 0/0, 5939 tests green; drills (the step returning at once; its own undo step) red only at that test, as predicted.

Codex on #1113: a message given back in front of what was typed (a failed send's text put back) had the import's end left behind by each empty line taken out, so the step went on into the typed text and took out its empty line after a table. The end now moves back with each one; a_message_put_in_front_leaves_the_typed_text_alone checks 1, 2 and 6 given tables in front of a typed table. Cloud run t1180p on 110961acc: clippy 0/0, base 5939 green; the drill without the step back red only there (6 given tables).
<!-- SECTION:FINAL_SUMMARY:END -->
