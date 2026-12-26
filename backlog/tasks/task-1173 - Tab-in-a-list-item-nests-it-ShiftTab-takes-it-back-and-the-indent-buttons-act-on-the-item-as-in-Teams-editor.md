---
id: TASK-1173
title: >-
  Tab in a list item nests it, Shift+Tab takes it back, and the indent buttons
  act on the item, as in Teams' editor
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-25T22:25:00Z'
updated_date: '2026-12-26T10:33:00Z'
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

Teams' editor (compose2, testpc1, 2026-12-25; compose5, testpc1, 2026-12-26, readings in TASK-1171's notes): Tab in a list item that has an item before it nests it under that one and the keyboard stays; Tab in a first item (also of a nested list) leaves the box. Shift+Tab at depth 1 keeps the keyboard in the box and takes the item out of the list as a plain paragraph. OST's box leaves for the toolbar on both today.

Step 2, the keys and the bar: Tab and Shift+Tab in a list item as Teams' editor does them, in the box, the message and the draft. No keyboard trap: with Tab nesting, a keyboard user's way out of a list is F6 / Ctrl+F6 (Shift+F6 back), as in Teams; Ctrl+Tab does nothing in the box, as in Teams'. Escape keeps doing nothing in the box: Teams' Escape opens "Discard draft?" for a new message or an edit, and when exactly it counts as one is not read yet, so OST gets no discard dialog until it is. The format bar's Increase/Decrease indent act on the item the caret is in, not the whole list as today (richtext.cpp's indent op sets the whole QTextList's indent).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Tab in a list item with an item before it at its level nests it under that one and the keyboard stays in the box; Tab in a first item, of a list or of a nested list, leaves the box as today; Shift+Tab in a nested item takes it back a level; Shift+Tab at depth 1 takes the item out of the list as a plain paragraph and the keyboard stays in the box
- [ ] #2 No keyboard trap from a list item at any depth: F6 / Ctrl+F6 move to the next section and Shift+F6 / Ctrl+Shift+F6 to the one before, as in Teams; Ctrl+Tab does nothing in the box, as in Teams'; Escape keeps doing nothing in the box (no discard dialog until Teams' rule for it is read)
- [ ] #3 The format bar's Increase/Decrease indent act on the item the caret is in, as Teams' do, not on the whole list
- [ ] #4 Measured against Teams on a test PC (Tab, Shift+Tab, the indent buttons), the readings in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Handed to callbar 2026-12-26 (coordinator). To Do until TASK-1171 is on main: until then only preparation (reading 1171's branch, the QML tests for #1 and #2, the plan). The keyboard-trap rule stays: Escape then Tab, and F6, always leave the box. compose3 (2026-12-26 06:52 UTC, testpc1) reads Teams' list keys, part of #4.

Prepared 2026-12-26 on main babc5d5f7 (local, not pushed until 1171 is on main): tst_compose_list_tab.qml, 12 cases. #1's 5 cases are red (Tab nests an item with a previous sibling at depth 1/2/3; Shift+Tab takes a depth 2/3 item back); the rest pass already (a first item's Tab leaves; Shift+Tab at depth 1 leaves and keeps the list; Escape then Tab at depth 1/2/3 and F6 at depth 1/3 leave). From TASK-1171's probe (compose, 2026-12-26 03:30 UTC): Qt writes a paragraph indent as a margin-left <p>, not a nested <li>, so nesting has to change the item's list, not its block indent.

Plan for when it starts (kept in the notes while the task is To Do):
1. After TASK-1171 is on main: the editor's state (richtext.cpp) gains listDepth (the list format's indent) and listPrev (an item before it at the same level).
2. "indent" and "outdent" in a list item act on that item only: it moves into a list one level deeper under the item before (joining that item's sub-list if it has one), or back out to the parent list. Paragraphs keep their margin indent. This is also #3: the format bar's Increase and Decrease indent use the same op.
3. ComposeBox: Tab in an item with listPrev applies "indent" and stays in the message; Shift+Tab with listDepth > 1 applies "outdent". Otherwise both leave as today. Escape, with nothing open, makes the next Tab leave; any other key clears that. F6 is untouched.
4. Tests: tst_compose_list_tab.qml (prepared: red for #1, green for #2 on main babc5d5f7). Export tests that a nested item survives the edit, the send and the draft (1171's edit_html and draft_html). A test that the indent op moves only the caret's item. Red drills by name.
5. #4: compose3's readings (2026-12-26 06:52 UTC, testpc1), then the indent buttons measured on a test PC.

Criteria corrected 2026-12-26 (coordinator) from compose5's readings of Teams 26334 (testpc1, in TASK-1171's notes, branch backlog-compose-lateanswers at 6603e0e2e):
- #1: Shift+Tab at depth 1 doesn't leave the box. The keyboard stays, and the item becomes a plain paragraph out of the list. Tab in item 2 or 3 nests it; Tab in a first item, also of a nested list, leaves the box.
- #2: Teams' Escape in a box with text opens "Discard draft?" (Close | Cancel | Discard, focus on Close). When Teams counts a box as a new message is not read yet (test-infra has it on its list), so OST keeps Escape doing nothing and gets no discard dialog.
- The way out of a list for keyboard users is F6 / Ctrl+F6 (Shift+F6 back). Compose5 read F6 from a list item going to Search. OST has it: Main.qml's and CoreAppWindow.qml's section shortcuts, and the box is the last section. Ctrl+Tab does nothing in Teams' box (measured empty, testpc1 2026-12-25), and OST's box does the same (ComposeBox.qml's onTabPressed).
- #3 stands.
- The plan above changes in step 3: Shift+Tab at depth 1 applies "outdent" to a paragraph and stays in the box, and Escape takes no part (no "Escape then Tab"). The prepared tst_compose_list_tab.qml cases for "Shift+Tab at depth 1 leaves" and "Escape then Tab leaves" are rewritten to the new #1 and #2.

Prepared tests rewritten to the corrected criteria (2026-12-26, local on ost-1173, not pushed until TASK-1171 is on main): tst_compose_list_tab.qml, 15 cases. #1's 6 are red on main (Tab nests at depth 1/2/3; Shift+Tab takes back at depth 2/3; Shift+Tab at depth 1 makes a paragraph and stays). #2's 5 pass already: Escape, Ctrl+Tab and Ctrl+Shift+Tab do nothing at depth 1/2/3, and F6, Ctrl+F6, Shift+F6 and Ctrl+Shift+F6 reach the sections at depth 1/3. Tab in a first item, of a list or of a nested list, leaves (2 pass).
<!-- SECTION:NOTES:END -->
