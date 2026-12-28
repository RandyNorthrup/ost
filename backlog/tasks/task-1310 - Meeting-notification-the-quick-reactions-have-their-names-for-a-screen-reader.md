---
id: TASK-1310
title: 'Notification banner: the quick reactions have their names for a screen reader'
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:26:00Z'
updated_date: '2026-12-28T13:52:00Z'
labels:
  - bug
  - accessibility
  - notifications
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the reactions row of a notification banner (desktop/qml/NotificationBanners.qml, the Repeater over the quick reactions) each reaction's Accessible.name is qsTr("React with %1").arg(parent.key), but this stands on the delegate itself, whose parent is the row: key isn't there, so a screen reader hears "React with undefined" for every reaction. Its picture and its tap read parent.key one level further in and are right. Found while the lint clean-up of TASK-0782 was read (reported by its author, confirmed in the code), not heard with a screen reader yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each quick reaction is announced by its own reaction, named as Teams names it
- [x] #2 A QML test reads the accessible name of each reaction, seen red on the code before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built 2026-12-27. The name was read from the delegate's parent, the row, which has no key; it has the delegate's own now. The words are Teams 26334's for it, "{{emoji}} emoji" (toastNotifications), so they come in every app language; "React with %1" had no translation. Teams puts the reaction's id in it ("yes emoji"), OST the name its message bar uses ("Like emoji").

- #2: tst_banner_reactions.qml reads all of them: Teams' four, with a skin tone, and a choice of one's own. On the code before: "React with undefined" for each.
- #1 is open until it is heard with a screen reader, on the look of TASK-1309 (2026-12-28).

Built so far (#1166): both criteria.

#1: heard on 2026-12-27 in Orca 50.2 (Qt 6.11.2, NotificationBanners.qml of this PR in a small test window, not the whole app). With the menu open, Orca's object navigation says "Like emoji, button", "Heart emoji, button", "Laugh emoji, button", "Surprised emoji, button". The words are Teams' own ("%1 emoji" with its emoticon names). The menu around them says only "dialog", as most of OST's dialogs do; that is a task of its own. Other screen readers weren't tried.

Reopened 2026-12-28: #1 was ticked after Orca read the names in a small test window with stand-in names; in the real app, right after its start, the same names are "yes emoji", "heart emoji", "laugh emoji" and "surprised emoji", because OST's emoji names load late and the text isn't read again. That is a task of its own; #1 is ticked again once its fix is read in the real app.

#1 again, 2026-12-28: with names that arrive late handled, the real app was read over the accessibility bus right after its start (two starts, no account, a virtual screen): "Like emoji", "Heart emoji", "Surprised emoji", before Teams' emoji names were there and after. Laugh's place held another emoji in that run; its name comes from the same list and is checked by a unit test. Not heard again in a screen reader.

In the real app on a real desktop, 2026-12-28 13:42 UTC, on linuxlt (KDE Plasma, 1920x1080), no account, with Teams' emoji names loaded beforehand: the accessibility bus gives "Send reaction" once, with the actions Press and SetFocus; with the reactions open it gives "Like emoji", "Heart emoji", "Laugh emoji" and "Surprised emoji". Not heard in a screen reader this time. The build was main of 2026-12-28 00:45 UTC with work that wasn't merged yet on top: more translated texts, OneDrive's filter field and the recap window's pills and High contrast colors.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A notification's quick reactions have their names for a screen reader: "Like emoji", "Heart emoji" and so on, Teams' own words, instead of "React with undefined" (#1166). tst_banner_reactions.qml reads each name, red before; heard once in Orca.
<!-- SECTION:FINAL_SUMMARY:END -->
