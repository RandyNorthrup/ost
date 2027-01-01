---
id: TASK-1173
title: >-
  Tab in a list item nests it, Shift+Tab takes it back, and the indent buttons
  act on the item, as in Teams' editor
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-25T22:25:00Z'
updated_date: '2027-01-01T00:07:00Z'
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
- [x] #1 Tab in a list item with an item before it at its level nests it under that one and the keyboard stays in the box; Tab in a first item, of a list or of a nested list, leaves the box as today; Shift+Tab in a nested item takes it back a level; Shift+Tab at depth 1 takes the item out of the list as a plain paragraph and the keyboard stays in the box
- [x] #2 No keyboard trap from a list item at any depth: F6 / Ctrl+F6 move to the next section and Shift+F6 / Ctrl+Shift+F6 to the one before, as in Teams; Ctrl+Tab does nothing in the box, as in Teams'; Escape keeps doing nothing in the box (no discard dialog until Teams' rule for it is read)
- [x] #3 The format bar's Increase/Decrease indent act on the item the caret is in, as Teams' do, not on the whole list
- [x] #4 Measured against Teams on a test PC (Tab, Shift+Tab, the indent buttons), the readings in the notes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Steps 1 to 5 as listed in the notes; step 3 as corrected there from compose5's readings. Left: the four Teams readings for #4 (slot tab1173, testpc2, 2026-12-28 18:25 UTC), then the code or the spec follows them if Teams differs.
<!-- SECTION:PLAN:END -->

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

Built so far (#1220): Tab, Shift+Tab and the format bar's indent buttons move the item the caret is in, not the whole list, with what is nested under it.
- #1: tst_compose_list_tab.qml: Tab nests an item with one before it, at each depth tested, and the keyboard stays; in a first item, of a list or of a nested one, Tab leaves the box; Shift+Tab takes a nested item back a level and makes a paragraph of one at the top level.
- #2: same file: Escape, Ctrl+Tab and Ctrl+Shift+Tab do nothing at any depth; F6, Ctrl+F6, Shift+F6 and Ctrl+Shift+F6 reach the sections.
- #3: the buttons and the keys run the same two steps in richtext.cpp (moveItems). rich_text::tests::exported_code_blocks does 20 moves and compares the box's HTML after each: alone, with nested items, joining a list, out of the list, several marked, undo, typing on, two cells of a table.
- Drills: six changes to the C++ and three to the QML each turned their own tests red (the whole list moving as before: 17 of the 20 moves).
- Runs: a cloud machine, 2026-12-28 00:02 UTC (on a29a71b2c): 1585 desktop tests, clippy, the C++ and QML lint green. On main 1c6bd9828d: all 23 QML files that use the box, green on Qt 6.10 and 6.11.
#4 stays open. Read for single items (compose5, in TASK-1171's notes): Tab, Shift+Tab, the indent buttons. Not read in Teams yet, and OST's own choice until then: Tab in a list inside a table's cell goes to the next cell; with several items marked the first one decides; an item that joins a nested list takes that list's kind; after an item leaves the middle of a numbered list the rest starts at 1 again.

After Codex's review of #1220 (2026-12-28, 3db7534a87), two more:
- In a table the cells come before the list: Shift+Tab goes to the cell before, and from the first cell out of the box, as before #1220. Its list part had taken the first cell's item out of the list. tst_compose_list_tab.qml has Tab and Shift+Tab in the first and the second cell.
- A numbered list that moves whole with the item above it keeps the number it starts at (it went back to 1); one that is split behaves as described above. exported_code_blocks has 26 moves now, 26 of 26 right on Qt 6.11 here; on Qt 6.10 they run in the PR's CI. The 23 QML files are green on both.
The four Teams readings for #4 take in both: a list in the first and in the second cell, and a list from 3 that goes along with its item.

Codex's third finding (2026-12-28, f65a402f15): lists side by side under a moved item were put into one, so a numbered item became a bullet.
- Only the items that are moved themselves join the list at their new level now. The lists nested under them go along as they are, each with its kind, its numbers and its start; the same for Tab and Shift+Tab, and for two numbered lists with different starts.
- Found with it: after Shift+Tab, the items that followed in the same numbered list became a second list. They now go on in the list before them.
- exported_code_blocks has 33 moves; five of the seven new ones are red on 3db7534a87. All 33 are right here on Qt 6.11 and 6.10.2. 3,600 random moves keep order, levels, kinds and numbers, and one undo takes each back.
- CKEditor 5 itself (44.3.0, its list code run in node) puts such lists into one and drops the start of a list that goes along. Teams' box is built on CKEditor, so Teams may do so too: the reading for #4 has these cases (18 in all). If it does, keeping the numbers is OST's own choice.

#4, the readings (slot tab1173, 2026-12-28 18:25-18:27 UTC, Teams 26334 on testpc2, OST Test 5's own box, nothing sent; 20 of 20 cases, the box's HTML read after each key). The indent buttons were read by compose5 on 2026-12-26 (in TASK-1171's notes).
- In a table's cell the list comes first. Second item, first or second cell: Tab nests it, Shift+Tab takes it back a level, at the top one out of the list as a paragraph in the same cell. First item: Tab goes to the next cell, from the last cell it adds a row. (Shift+Tab in a first item of a cell wasn't read.)
- Several items marked: b and c of four nest together and come back together; a second Shift+Tab makes both paragraphs. With the list's first item among them, Tab leaves the box and nothing moves. An item the marking only touches at its edge doesn't move: marked from the end of b into c, only c nests; from the start of b to the start of c, only b.
- An item that nests under one with a list already there joins it and takes its kind (a bullet becomes 2., a number a bullet). Shift+Tab doesn't give the old kind back: it stays in a list of the other kind of its own.
- The middle one of three taken out of a numbered list: the rest starts at 1 again, in a list from 3 at 3 again.
- A list from 3 that goes along with its item keeps the 3, both ways. Lists of two kinds, or two numbered ones, side by side under an item: Teams' box makes one of them as soon as they are there.
OST against it: the table's cells are the one change (PR of branch task-1173-table-lists; #4 is ticked once it's on main). Kept on purpose, in docs/parity/chat.md: lists side by side stay apart with their numbers, and an item that comes back joins its old list again. Two small differences go into a task of their own: the rest of a list from 3 (OST starts at 1), and items only touched by the marking's edge (not compared in OST yet).

Built so far (#1679), the last piece: in a table's cell Tab and Shift+Tab move the list item first, as Teams 26334 does; a first item's Tab goes to the next cell, and from the last cell it adds a row. A cell without a list keeps the table's keys.
- tst_compose_list_tab.qml: first and second item, in the first, the second and the last cell, and a table without a list. The old order put back for each key on its own turned its cases red. Every QML test that uses the message box is green on Qt 6.10 and 6.11; all 17 checks green on 756cc55411, Codex without a finding.
- #4: ticked on the readings above (the keys) and compose5's (the indent buttons).
- Not read in Teams: Shift+Tab in a first item of a cell. OST takes the item out of the list there, by the rule read for lists outside a table. Nothing of it stays open here: #4 asks for the keys and the buttons, and these are read. The reading goes with the two small differences named above into their own task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Tab and Shift+Tab in the message box move the list item the caret is in, with what is nested under it, and the format bar's indent buttons do the same, as in Teams 26334 (#1220). In a table's cell the list comes before the cells (#1679). F6 and Ctrl+F6 leave the list at any depth, so there is no keyboard trap.

Checked by tst_compose_list_tab.qml, 33 moves in exported_code_blocks and 20 cases read in Teams on a test PC. OST differs on purpose in two places, written down in docs/parity/chat.md: lists side by side under a moved item stay apart with their numbers, and an item that Shift+Tab brings back joins the list it came from again.
<!-- SECTION:FINAL_SUMMARY:END -->
