---
id: TASK-1206
title: Buttons that can be on or off, or open a menu, tell assistive tech so
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-26T09:43:00Z'
updated_date: '2026-12-27T00:02:00Z'
labels:
  - a11y
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
About 15 plain buttons, and up to 9 items with no role nearby, set Accessible.checked without Accessible.checkable (for example the format bar's Bold, the call quality survey's and Adaptive Cards' toggles), so a screen reader may never hear that Bold is on. Check boxes and radio buttons are fine: Qt makes those roles checkable by itself. The format bar's buttons that open a dialog or a menu (text highlight, font color, font size, insert link, the paragraph style, the three table buttons, More) are plain buttons to assistive tech, where Teams 26334 (compose4, 2026-12-26, testpc1) marks them as opening a dialog, and More a menu.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every button with an on/off state tells assistive tech it can be on or off, and which it is; a lint or a test fails for a Button with Accessible.checked and no Accessible.checkable
- [x] #2 In the format bar, the buttons that open a dialog or a menu say so as Teams' do, with the role Qt really passes on to AT-SPI (ButtonDropDown or ButtonMenu, read in Qt's Linux accessibility bridge); if a role only changes what Orca speaks for the worse, it is left and the notes say why
- [x] #3 Read back over AT-SPI on a box without a screen: the role and states of Bold (off and on), Font color and More
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (TASK-1206 PR, commits 5bf42f2b5 and 987acb979): #1, every on/off button in desktop/qml says it is checkable (24 files), and tools/lint/qml_checkable.py fails for a Button with Accessible.checked and no Accessible.checkable (its own tests in tools/lint/test_qml_checkable.py). #2, More in the format bar is a ButtonMenu (PUSH_BUTTON_MENU over AT-SPI 2.60 and later), as Teams' opens a menu; a choice of one is a radio button. #3 is read back in slot s1206 on linuxlt.

Read back (#3), s1206 on linuxlt 2026-12-26 13:55 UTC, no screen, no account, AT-SPI with Qt 6.10.2's qml runtime, the bar at this branch's QML (wide and narrow) and main's: accessibility proven on by the control sample (a checked check box reads checkable,checked).
- Bold: role button, states checkable (off) and checkable,checked (after Bold on); main's: button, no checkable (off), checked without checkable (on).
- Font color: role button (a dialog opener stays a button, as #2 says), in both.
- More options: role push button menu (Qt's ButtonMenu), in the wide and the narrow bar; main's: button. The push button menu reads without the focusable state main's button had on the same item (a Rectangle with a TapHandler): with the Button role Qt said focusable, with ButtonMenu it doesn't. The More button can't take keyboard focus either way (a Rectangle with a TapHandler); that's the keyboard gap of its own, not this task's.

Built so far (#1060): all three criteria, with the read-back over AT-SPI above. The format bar's own keyboard use is TASK-0857's.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A button that can be on or off now says so to a screen reader, and which it is (#1060). Before, 24 files set Accessible.checked alone, which a screen reader doesn't speak for a plain button.

- On/off buttons (the format bar's Bold and its neighbours, reaction pills, the sharing bar's toggles and others) are checkable. A choice of one (the call survey's thumbs, the effect tiles, Settings' instruction tabs) is a radio button, and a state that is only shown is no toggle.
- More options in the format bar is a menu button. The bar's buttons that open a dialog stay buttons: ButtonDropDown reaches AT-SPI as the same push button.
- tools/lint/qml_checkable.py fails for a Button with Accessible.checked and no Accessible.checkable.
- Tests: tools/lint/test_qml_checkable.py and desktop/tests/tst_format_bar.qml. Read back over AT-SPI on linuxlt, 2026-12-26 (s1206): Bold off and on, Font color, More options.
<!-- SECTION:FINAL_SUMMARY:END -->
