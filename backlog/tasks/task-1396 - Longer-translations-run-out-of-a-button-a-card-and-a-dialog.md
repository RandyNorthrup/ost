---
id: TASK-1396
title: Longer translations run out of a button, a card and a dialog
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T10:10:00Z'
updated_date: '2026-12-28T11:02:00Z'
labels:
  - desktop
  - bug
  - qml
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by looking at OST in German, Polish and Arabic without an account (TASK-1346, 2026-12-28). Three places have a size measured for the English text:

- Report a concern (Teams free): one reason runs out of the dialog in Polish and is cut, in Arabic it reaches the edge. In German the line with Privacy and cookies needs two lines and the second one stands beside Cancel and Send.
- Settings, Plans and upgrades: a benefit never wraps. In Polish two lie over the free card and one of its texts can't be read, in German one sticks out of the free card.
- Keyboard shortcuts: Apply is 62 wide, the German word is wider than the button.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the three places a longer text wraps or its button grows: nothing lies over something else or is cut, and what stands below moves down
- [x] #2 In English the three look as before (same places and sizes)
- [x] #3 A QML test gives each place a longer text and is seen red without the fix
- [x] #4 Looked at in German, Polish and Arabic in the running app
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Report a concern: the reasons wrap, the dialog is as high as its content with the last line and the buttons, and scrolls in a short window. The line that says a report didn't send was cut at the bottom in every language, English too (12 pixels were left for it); its height counts now.
- Plans and upgrades: the benefits wrap at the card's width and both cards grow when the lines need it.
- Keyboard shortcuts: Apply is as wide as its word, at least 62 as before.

Evidence, 2026-12-28:

- #1, #3: tst_long_texts.qml (12 tests) gives each place a longer text and compares the edges. Passed on Qt 6.11.2 and 6.10.2. With the three files as they were, the cases with longer texts are red and the English ones green; the case for the line about a failed report is red without its own part of the fix.
- #2: the same file compares the English places and sizes with those measured before the change. Only the dialog with the line about a failed report is 13 higher, because that line was cut.
- #4: looked at in German, Polish and Arabic in the running app, drawn without a screen, with Teams' own translations and no account. In Polish and Arabic the longest reason has two lines and is whole, in German the last line has two and stands clear of Cancel and Send. In all three languages every benefit stays in its card and Apply holds its word. The line about a failed report was not looked at in these languages; its longest translation is 309 wide, and it has 550.

Seen on the same pictures and not part of this: in Arabic the hint inside an empty field stands at the left end, away from the icon and the cursor.
<!-- SECTION:NOTES:END -->
