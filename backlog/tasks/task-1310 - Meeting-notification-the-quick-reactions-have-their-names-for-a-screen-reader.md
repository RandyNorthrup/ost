---
id: TASK-1310
title: 'Notification banner: the quick reactions have their names for a screen reader'
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:26:00Z'
updated_date: '2026-12-27T15:46:00Z'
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
- [ ] #1 Each quick reaction is announced by its own reaction, named as Teams names it
- [x] #2 A QML test reads the accessible name of each reaction, seen red on the code before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built 2026-12-27. The name was read from the delegate's parent, the row, which has no key; it has the delegate's own now. The words are Teams 26334's for it, "{{emoji}} emoji" (toastNotifications), so they come in every app language; "React with %1" had no translation. Teams puts the reaction's id in it ("yes emoji"), OST the name its message bar uses ("Like emoji").

- #2: tst_banner_reactions.qml reads all of them: Teams' four, with a skin tone, and a choice of one's own. On the code before: "React with undefined" for each.
- #1 is open until it is heard with a screen reader, on the look of TASK-1309 (2026-12-28).
- For 0.6.11 too: the same line stands in v0.6.9.
<!-- SECTION:NOTES:END -->
