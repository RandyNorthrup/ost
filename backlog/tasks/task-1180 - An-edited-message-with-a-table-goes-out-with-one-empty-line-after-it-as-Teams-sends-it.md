---
id: TASK-1180
title: >-
  An edited message with a table goes out with one empty line after it, as Teams
  sends it
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-26T01:14:00Z'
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
- [ ] #1 A table alone, as Teams sends it, put through the box's import and export (an edit, then the send) three times in a row goes out each time exactly as Teams sends it: one empty paragraph before the table and one after
- [ ] #2 A table between two paragraphs gains no empty paragraph over three edits in a row
- [ ] #3 A draft with a table keeps today's shape (one empty paragraph before and one after)
- [ ] #4 A test runs both shapes through three rounds on the Qt thread (with the box's other export tests) and goes red with the fix taken out
<!-- AC:END -->
