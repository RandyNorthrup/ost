---
id: TASK-1206
title: Buttons that can be on or off, or open a menu, tell assistive tech so
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-26T09:43:00Z'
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
- [ ] #1 Every button with an on/off state tells assistive tech it can be on or off, and which it is; a lint or a test fails for a Button with Accessible.checked and no Accessible.checkable
- [ ] #2 In the format bar, the buttons that open a dialog or a menu say so as Teams' do, with the role Qt really passes on to AT-SPI (ButtonDropDown or ButtonMenu, read in Qt's Linux accessibility bridge); if a role only changes what Orca speaks for the worse, it is left and the notes say why
- [ ] #3 Read back over AT-SPI on a box without a screen: the role and states of Bold (off and on), Font color and More
<!-- AC:END -->
