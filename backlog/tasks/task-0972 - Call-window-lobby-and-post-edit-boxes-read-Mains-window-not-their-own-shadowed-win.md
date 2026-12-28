---
id: TASK-0972
title: >-
  A channel reply's edit box in a thread view read Main's window, not its own
  (shadowed win)
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-22T05:02:00Z'
updated_date: '2026-12-26T23:41:00Z'
labels:
  - bug
  - calls
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since #354 merged on main (2026-12-17 02:24 UTC; 52b7537a3) ComposeBox.qml (and Conversation.qml) declared readonly property var win: window. PostThread.qml is id: win and makes a reply's or a meeting post's edit box (editComponent, a ComposeBox) in a Component of its own; PostThread's components aren't Bound, so there the object's own properties are found before the outer component's ids: the box's chatId: win.channelId, chatTitle, editTeamId and editTeamName read Main's window (undefined, so empty). CallWindow.qml and PreJoin.qml are id: win too but have pragma ComponentBehavior: Bound, where the outer id wins: their chat and lobby panes were never affected (the before/after harness run on testpc2 shows both the same). No release had it (v0.6.0 and v0.6.1 don't contain 52b7537a3).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Conversation and ComposeBox no longer declare a property that an outer id of the files that make them is named
- [x] #2 qml_outer_id_shadow.test.mjs passes over all of desktop/qml on main
- [x] #3 A QML test makes a Conversation in a nested Component under an outer id win and reads the outer one
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Rename the window property to mainWindow in both files (8 uses, all root.win). Test plus red drill. Lands before main's port of TASK-0951, whose scan test needs it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (calls agent, 2026-12-21): Conversation.qml and ComposeBox.qml call Main's window mainWindow (8 uses, all root.). desktop/tests/tst_outer_win_id.qml makes each in a Loader's Component under an outer id win: passes; red drill with the old name, both fail reading 'main'. lint.sh qml OK, JS suite unchanged. AC 2 is met once main's port of TASK-0951 (which brings qml_outer_id_shadow.test.mjs) is stacked on this: that scan found it, 63 findings on main, none after.

Before/after (testpc2, 2026-12-22 07:38-08:07 UTC, harness --outer-win-test, offscreen, no account): before, OUTERWIN edit chatId '' chatTitle '' team '' '' with 4 'Unable to assign [undefined] to QString' at PostThread.qml:1200-1202; after, chatId 19:outerwin@thread.tacv2, chatTitle OST harness channel, team outerwin-team / OST harness team. Chat pane and lobby pane the same both times (Bound). The scan test treats a Bound file as one context: on main as it was it finds PostThread's 8 uses only.

State check 2026-12-26 (main 169e81628): #2: node --test desktop/tests/qml_outer_id_shadow.test.mjs passes on 169e81628, its scan over all of desktop/qml ("no QML file uses an outer id its object shadows") included. Nothing is open.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Conversation and ComposeBox no longer declare a property named like an outer id of the files that make them (win is mainWindow), so a Conversation made in a nested Component reads the right window. A node test scans all of desktop/qml for such shadowing, and tst_outer_win_id.qml makes both under an outer id win.
<!-- SECTION:FINAL_SUMMARY:END -->
