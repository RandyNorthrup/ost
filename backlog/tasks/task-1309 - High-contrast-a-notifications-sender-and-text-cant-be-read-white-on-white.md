---
id: TASK-1309
title: 'High contrast: a notification''s sender and text can''t be read, white on white'
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:20:00Z'
labels:
  - accessibility
  - notifications
  - qml
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In High contrast OST's own notification of a message is a white card with the sender, the text, the account line and the buttons' icons in white: only the picture and the quick reply box can be seen. The keyboard's outline around the card is white too. Seen in an offscreen picture of NotificationBanners.qml on 2026-12-27 (Qt 6.11.2), beside the same notification in Light, where all of it shows.

Since 8f226547d (2026-11-15, the High contrast theme): the card's fill became #FFFFFF there (root.fill), its texts and icons stayed "white". The card of an incoming call has a picture of its own as its background, and its texts can be read.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In High contrast the account line, the sender, the subtitle, the text, the buttons' icons and Reply have a contrast of 4.5 to 1 or more (icons 3 to 1) on the card, in the normal and the compact size, for every kind of notification with a card of its own
- [ ] #2 The keyboard's outline around the card has 3 to 1 or more against it in High contrast
- [ ] #3 Light and dark look as before
- [ ] #4 A QML test measures it, red before
<!-- AC:END -->
