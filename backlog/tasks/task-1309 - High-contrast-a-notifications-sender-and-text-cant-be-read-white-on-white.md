---
id: TASK-1309
title: 'High contrast: a notification''s sender and text can''t be read, white on white'
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:20:00Z'
updated_date: '2026-12-27T17:58:00Z'
labels:
  - accessibility
  - notifications
  - qml
  - bug
  - calls
  - sharing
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
- [x] #1 In High contrast the account line, the sender, the subtitle, the text, the buttons' icons and Reply have a contrast of 4.5 to 1 or more (icons 3 to 1) on the card, in the normal and the compact size, for every kind of notification with a card of its own
- [x] #2 The keyboard's outline around the card has 3 to 1 or more against it in High contrast
- [x] #3 Light and dark look as before
- [x] #4 A QML test measures it, red before
- [x] #5 The other small windows that draw a card of their own can be read in High contrast, at rest and with the pointer on each of their buttons
- [ ] #6 Looked at once on a real PC in High contrast: a message's notification, a meeting's and a call's
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built 2026-12-27. The card's colors in High contrast are Teams 26334's (its notifications-app's styles with docs/spec/teams-tokens-high-contrast.json): black with a 1 px white edge, white texts and icons, a black reply box with a white edge, the first action and all call buttons white with black on them, #1AEBFF under the pointer, no blurred picture behind a call.

- #1, #2, #4: tst_banners_in_high_contrast.qml draws every kind of notification (message, activity, a team's mention, the test one, a meeting that started, a call), normal and compact, and reads each text, the edge and the outline out of the picture. Icons can't be drawn in a QML test (their pictures come from Rust): for them the fill is read where they lie, and the color they ask for is compared with it. Qt 6.11.2 and 6.10.2: 62 of 62; on the code before 18 fail, all in High contrast (1.0 to 1). The outline drawn black instead: 6 fail.
- #3: pictures of all six kinds in both sizes, before and after, are the same byte for byte in light and dark (24 of 24).
- #5: 22 small windows and four kinds of tooltip drawn in High contrast, dark and light. Faults found and fixed: Give control, Take control (white on light blue at rest, 1.5 to 1) and Deny with the pointer on it (ControlAlert.qml); what is switched on in the sharing bar and the chosen layout in the share tray (1.4 to 1.5 at rest), their buttons, rows and menus with the pointer on them; a status banner's Dismiss with the pointer on it; the hint "Give control of your screen to", which had the desktop's color (1.0 in High contrast, 1.2 in dark). tst_small_windows_in_high_contrast.qml: 35 of 35, on the code before 2 of ControlAlert's 9 and 10 of the 35 fail. No fault in High contrast: the lobby notice, the Channel Agent's, muted, no microphone, room device, call alerts, breakout invitation, missing updates, Avatars, unsent quick messages, the undo button, the compact call window, the call monitor's suggestion, the captions window, Outlook's email reminder, the custom reminder, the camera hint, the tooltips, the app's message bar ("Your item has been saved").
- #6 is open: booked for 2026-12-28 11:40 UTC on linuxlt.
- For 0.6.11: the notification's colors and ControlAlert, on v0.6.9's files.

Built so far (#1166): #1 to #5, the notifications, the control questions, the sharing bar, the share tray and the status banner. #6, a look at a message's, a meeting's and a call's notification on a real PC in High contrast, is open; it is booked for 2026-12-28 11:40 UTC on linuxlt.
<!-- SECTION:NOTES:END -->
