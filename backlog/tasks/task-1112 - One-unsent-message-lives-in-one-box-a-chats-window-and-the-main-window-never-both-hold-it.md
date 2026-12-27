---
id: TASK-1112
title: >-
  One unsent message lives in one box: a chat's window and the main window never
  both hold it
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-24T16:40:00Z'
updated_date: '2026-12-27T18:10:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A chat open in its own window (the pop-out) and shown in the main window at the same time: the window's box saves the chat's draft (text, pictures, quote) and the main window's box loads that draft when it shows the chat, while the window still holds the message too (its files stay in the window only). The same unsent message is then in two boxes; two Sends put it out twice, or half in each. Seen offline in the box-split scenario on 18792afed and 2306640ee (the given-back message in the pop-out, then the main window opening the same chat); by the code it is in 0.6.0 and 0.6.4 as well (saveDraft has no window guard, loadDraft reads the chat's draft).

Rule: a chat's draft belongs to one box at a time. While the chat's window is open the main window's box does not load that draft, or it shows it and both boxes follow each other as Teams does. Check what Teams desktop does (the same chat in a pop-out and in the main window, text typed in one) in a Teams slot before building.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With a chat's window open, the main window showing that chat never holds a second copy of the window's unsent message (text, pictures, quote, files)
- [ ] #2 What Teams desktop does with the same chat in a pop-out and in the main window is checked in a Teams slot and the behaviour matches it (one box at a time, or both kept in step)
- [ ] #3 Sending from either box puts the message out once; a QML test covers the window-open case
- [ ] #4 The chat's window opens: the unsent message in the main window's box moves into it whole (text, pictures, files, quote, importance, schedule); one the window can't hold whole stays in the main window's box and the window opens empty
- [ ] #5 The chat's window closes: its unsent message moves back whole when the main window's box has none for the chat; else nothing is overwritten or lost, and the window's message can be got back (the window opened again, its own row in Drafts), also after a restart; tested
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: branch parked/task-1112-local (in ~/coding/ost), one commit on main of 2026-12-24, 613e18cec: a red test, desktop/tests/tst_chat_draft_one_box.qml (with a chat's window open, the main window's box holds the window's message too). Missing: the fix, the Teams slot (#2), the send-once case (#3), drills.

State check 2026-12-26 (main babc5d5f7): none of this task's code is on main (the red test 613e18cec is on parked/task-1112-local, there is no fix yet), so no criterion can be proven; In Progress is right. Missing: the fix, the Teams slot (#2), the send-once case and test (#3), drills.

Known from #976 (2026-12-26, coordinator): at a refused sign-in, boxesSaveDue has every chat box save whole (its draft and options). A chat's own window and the main window open on the same chat both do, in no fixed order, so the later write replaces the other's. One box per unsent message (this task) settles it; until then #976 leaves it as it is.

Decided 2026-12-27 (coordinator): one unsent message lives in one box, also where Teams shows it in two. This goes beyond Teams on purpose: a message sent twice helps nobody.

What Teams 26334 does, measured on 2026-12-27 05:50 UTC with the chat's window and the main window both open:
- While both boxes stay as they are, each keeps its own message: text typed in one, and a picture pasted in the chat's window, didn't show in the other (read at 1, 3 and 10 s). The window closed: the main window kept its own. Opened again: the window's text was back.
- It stores one draft per chat all the same. Once the main window's box was built anew (a right click on a message in it and Escape came before), it showed the window's text and picture, and its own text was gone; so it stayed while the window was closed and opened again. The box that saved last wins, and the other's message is lost. That is also how its code reads: one draft per chat, with nothing of a window in its key.

Corrected 2026-12-27: until then this note said the window's text and picture never reach the main window. They do, as above; the reading had been taken from the first minute only.

Not measured yet: text typed first and the window opened after, the main window going to another chat and back, a quote, files. They are the next Teams look; its readings go here.
<!-- SECTION:NOTES:END -->
