---
id: TASK-1288
title: A click on a button in a dialog or menu also clicks what lies under it
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T06:08:00Z'
updated_date: '2026-12-31T14:53:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Close in the Create team dialog also opens the template card that lies under it (seen in the real files, offscreen, 2026-12-27; Qt 6.11 and 6.10.2 alike). The same can happen under every dialog, menu and flyout of the app, whether it dims the window or not. Cause: a TapHandler with the default gesture policy takes a press only passively. Qt then counts the press as taken, so the popup itself doesn't get it, and goes on offering it to the handlers of everything beneath, where nothing holds it exclusively: a TapHandler there taps too. A button with ReleaseWithinBounds, a press on plain text and a MouseArea beneath are not affected. TASK-1005 was the same cause in the search suggestions. TASK-1217's lint stops at popups on purpose and can't find it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No press in an open popup reaches anything under it: left, right and double click and touch, with and without a dimmed window, also a popup over a popup. The matrix is a test that is red without the fix on Qt 6.10 and 6.11
- [x] #2 Everything in a popup works as before: selecting text, scrolling by drag and wheel, sliders, dragging, long press, links, and a click outside closes it exactly as before
- [x] #3 Proven for every popup in the app: a test opens the real ones in turn over a catcher and presses every button that shows, and nothing arrives below
- [x] #4 The lint finds a popup without the shared part (red drill)
- [x] #5 Whether v0.6.9 has it is read with the same matrix on its own files
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Known and left (2026-12-27): a popup that closes on the press itself, not on letting go. No popup of the app does that today (every mouse handler that closes one acts on letting go). If one ever does, and the app hangs for a moment just then while the person already starts to drag something on the page, that one drag does nothing: the chat or the window stays where it is, and dragging again works. Without the hang the drag works at once. Why: the popup's shield never hears that such a press ended, so the page's drags come back only with the next turn of the event loop (popup_press.mjs, release).

Built 2026-12-27. PopupShield.qml keeps a press in the popup it was made in: a TapHandler that takes it, and a DragHandler that takes nothing and tells popup_press.mjs. FluentSurface (as a popup's background), PopupStart, and PlainMenu, PlainComboBox and PlainTip (look-alikes of Qt's own, compared with them by a test) have one; it is made as the popup first shows, so 143 surfaces in a chat of 300 messages and 34 in the calendar's week carry none. AppDrag.qml stands in for every DragHandler and leaves a press alone that began in a popup above it.
Tests on Qt 6.11.2 and 6.10.2: tst_popup_press.qml (116), tst_popup_press_app.qml (138 of the app's popups; LoopPage is out, it starts a web view as it is made; it passed in the cloud run at 4c02a1ef1), tst_app_drags.qml (5). PreJoin, SharingControlBar and AnnotationOverlay are windows of their own and were pressed in them once by hand-written code, 146 presses, none through.
#5: v0.6.9 has it. With its own FluentSurface the matrix is red for clicks and for drags, on both Qt versions; the app's popups are red in 38 of the first 40, the run ended there.
Drills in the cloud at 4c02a1ef1: 18 of 18 red, 16 with the text written down before; 1 and 4 were red in the tests meant, my text named them wrongly. Desktop Rust 1286 passed there.
Rehearsal in a headless KWin with mock services (78a9001fb against 04d137004): a dialog's button over a template card opened the card before, not now; a drag from a chat menu's row took the chat beneath along before, not now; the window, the chat list's edge and a chat drag right after a dialog closes on both. First frame 817 and 811 ms, memory 371.6 and 373.5 MB, two starts each.
With a real test account on 2026-12-28, in a nested KWin session with its own pointer (not a real desktop), this change (0ab09c4ee1) beside its base (423e42fc70), 306 chats:
- A dialog's button over a template card: the base opened the card beneath, this change doesn't.
- The window by its title bar and a chat in the list, each dragged right after a dialog closed: they move on both. Settings > Files, a switch pressed twice: right on both.
- The chat list's edge, dragged right after a dialog closed: it didn't move on either build, so it says nothing about this change. In the rehearsal with mock services it moved on both. Why it didn't here isn't known.
- A drag from a chat menu's row: not shown. The menu lay over no other chat; only the rehearsal has it.
- Ten starts each: first frame 861 ms (base 858), memory 345.1 MB (base 345.0), medians.
NOT RUN: a real touch screen, a real desktop.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A press in a popup stays in the popup it was made in: a click, double click, touch or drag in a dialog, menu or flyout no longer reaches what lies under it. PopupShield.qml keeps the press; it sits in FluentSurface (as a popup's background), PopupStart, and look-alikes of Qt's own menu, choice list and tip. AppDrag.qml stands in for every DragHandler and leaves a press alone that began in a popup above it. The keyboard lint refuses a popup without the shield and a bare DragHandler, without a baseline. The matrix of presses, the app's own popups and the app's drags are tests on both Qt versions; a look with a real account showed the click on a dialog's button that opened the card beneath before and doesn't now.
<!-- SECTION:FINAL_SUMMARY:END -->
