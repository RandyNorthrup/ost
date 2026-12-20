---
id: TASK-0915
title: >-
  QML: final on Theme.qml's properties once the minimum Qt is 6.10 (colours
  compile to C++)
status: To Do
assignee: []
created_date: '2026-12-19T15:40:00Z'
labels:
  - performance
  - qml
dependencies:
  - TASK-0666
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0666 reads the theme typed (`<root id>.th.<token>`), but qmlcachegen still reads Theme.qml's properties through QVariant because they can be shadowed ("Member <x> of ... th with type Theme can be shadowed"). Colours, 2728 of the ~5400 theme reads in desktop/qml, then do not compile to C++ at all ("Cannot generate efficient code for internal conversion ... QColor (stored as QVariant)"); strings and ints do.

Marking Theme's properties `final` fixes that on Qt 6.10 and later. TitleBar.qml with Qt 6.10.2's qmlcachegen --dump-aot-stats, as the build compiles module com.ost.desktop: 707 bindings compiled at main 85636c87f, 789 with root.th (TASK-0666 step 1), 870 with root.th and `final` (+163 over main, +81 over step 1).

It cannot land while Qt 6.9 is supported: Qt 6.9.3 cannot parse `final` on a QML property (its qml runtime: "Unexpected token `reserved word'"), and README, CONTRIBUTING and docs/desktop.md give Qt 6.9 as the minimum. Do it when the minimum moves to 6.10.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 README, CONTRIBUTING and docs/desktop.md give Qt 6.10 or later as the minimum before this lands
- [ ] #2 Theme.qml's colour, string, int, bool and real properties are final, and nothing in desktop/qml overrides one (qmllint clean against its baseline)
- [ ] #3 qmlcachegen --dump-aot-stats counts of compiled bindings before and after are recorded for the start-up files (Main, TitleBar, ChatList, AppRail, Conversation, ComposeBox)
- [ ] #4 Light, dark, classic, high-contrast and zoom changes still restyle every surface live, including call windows with their own theme
<!-- AC:END -->
