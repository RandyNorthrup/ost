---
id: TASK-1173
title: >-
  Tab in a list item nests it, Shift+Tab takes it back, and the indent buttons
  act on the item, as in Teams' editor
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-25T22:25:00Z'
updated_date: '2026-12-26T05:43:00Z'
labels:
  - compose
  - rich-text
dependencies:
  - TASK-1171
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Step 2 of nested lists in the box, after TASK-1171 (step 1: the export writes nested lists as nested lists, so what the keys make survives the send).

Teams' editor (compose2, testpc1, 2026-12-25): Tab in a list item nests it under the item before, Shift+Tab takes it back. OST's box leaves for the toolbar instead (no keyboard trap, which stays so).

Step 2, the keys and the bar: Tab in a list item nests it under the one before, Shift+Tab takes it back, as Teams' editor does, in the box, the message and the draft. Edges: an item nests only when it has a previous sibling; Shift+Tab at depth 1 leaves the box and keeps the list; no keyboard trap anywhere (F6, and Escape then Tab, still leave). The format bar's Increase/Decrease indent acts on the item the caret is in, not the whole list as today (richtext.cpp's indent op sets the whole QTextList's indent).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Tab in a list item with a previous sibling nests it under that one; Shift+Tab takes it back a level; Shift+Tab at depth 1 leaves the box and keeps the list; Tab in a first item leaves as today
- [ ] #2 No keyboard trap from a list item at any depth: F6, and Escape then Tab, leave the box
- [ ] #3 The format bar's Increase/Decrease indent act on the item the caret is in, as Teams' do, not on the whole list
- [ ] #4 Measured against Teams on a test PC (Tab, Shift+Tab, the indent buttons), the readings in the notes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. After TASK-1171 is on main: the editor's state (richtext.cpp) gains listDepth (the list format's indent) and listPrev (an item before it at the same level).
2. "indent" and "outdent" in a list item act on that item only: it moves into a list one level deeper under the item before (joining that item's sub-list if it has one), or back out to the parent list. Paragraphs keep their margin indent. This is also #3: the format bar's Increase and Decrease indent use the same op.
3. ComposeBox: Tab in an item with listPrev applies "indent" and stays in the message; Shift+Tab with listDepth > 1 applies "outdent". Otherwise both leave as today. Escape, with nothing open, makes the next Tab leave; any other key clears that. F6 is untouched.
4. Tests: tst_compose_list_tab.qml (prepared: red for #1, green for #2 on main babc5d5f7). Export tests that a nested item survives the edit, the send and the draft (1171's edit_html and draft_html). A test that the indent op moves only the caret's item. Red drills by name.
5. #4: compose3's readings (2026-12-26 06:52 UTC, testpc1), then the indent buttons measured on a test PC.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Handed to callbar 2026-12-26 (coordinator). To Do until TASK-1171 is on main: until then only preparation (reading 1171's branch, the QML tests for #1 and #2, the plan). The keyboard-trap rule stays: Escape then Tab, and F6, always leave the box. compose3 (2026-12-26 06:52 UTC, testpc1) reads Teams' list keys, part of #4.

Prepared 2026-12-26 on main babc5d5f7 (local, not pushed until 1171 is on main): tst_compose_list_tab.qml, 12 cases. #1's 5 cases are red (Tab nests an item with a previous sibling at depth 1/2/3; Shift+Tab takes a depth 2/3 item back); the rest pass already (a first item's Tab leaves; Shift+Tab at depth 1 leaves and keeps the list; Escape then Tab at depth 1/2/3 and F6 at depth 1/3 leave). From TASK-1171's probe (compose, 2026-12-26 03:30 UTC): Qt writes a paragraph indent as a margin-left <p>, not a nested <li>, so nesting has to change the item's list, not its block indent.
<!-- SECTION:NOTES:END -->
