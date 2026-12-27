---
id: TASK-1288
title: A click on a button in a dialog or menu also clicks what lies under it
status: To Do
assignee: []
created_date: '2026-12-27T06:08:00Z'
updated_date: '2026-12-27T15:32:00Z'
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
- [ ] #1 No press in an open popup reaches anything under it: left, right and double click and touch, with and without a dimmed window, also a popup over a popup. The matrix is a test that is red without the fix on Qt 6.10 and 6.11
- [ ] #2 Everything in a popup works as before: selecting text, scrolling by drag and wheel, sliders, dragging, long press, links, and a click outside closes it exactly as before
- [ ] #3 Proven for every popup in the app: a test opens the real ones in turn over a catcher and presses every button that shows, and nothing arrives below
- [ ] #4 The lint finds a popup without the shared part (red drill)
- [ ] #5 Whether v0.6.9 has it is read with the same matrix on its own files
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Known and left (2026-12-27): a popup that closes on the press itself, not on letting go. No popup of the app does that today (every mouse handler that closes one acts on letting go). If one ever does, and the app hangs for a moment just then while the person already starts to drag something on the page, that one drag does nothing: the chat or the window stays where it is, and dragging again works. Without the hang the drag works at once. Why: the popup's shield never hears that such a press ended, so the page's drags come back only with the next turn of the event loop (popup_press.mjs, release).
<!-- SECTION:NOTES:END -->
