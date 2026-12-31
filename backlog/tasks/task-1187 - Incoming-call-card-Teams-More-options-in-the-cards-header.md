---
id: TASK-1187
title: 'Incoming call card: Teams'' More options in the card''s header'
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T03:09:00Z'
updated_date: '2026-12-31T01:55:00Z'
labels:
  - calls
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334's incoming 1:1 call toast (its own toasts window) has four buttons: More options (a menu), Dismiss notification, Accept with audio, Decline call (cb1226s, 2026-12-26 02:40 UTC, A-toast.json, read 5.5 s after the call started). OST's call card (NotificationBanners.qml callCard) has Dismiss notification and the accept/decline buttons but no More options. The menu's items weren't opened yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The items of Teams 26334's More options on an incoming 1:1 call toast are read live (opened, nothing pressed) and noted
- [x] #2 OST's call card has the same More options button and items, each doing what Teams' does
- [x] #3 A QML test and a red drill by name
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26334's toast More options read live (done, #1).
2. OST's call card gets the same More options button and its one item, Go to Call settings, opening OST's call settings as Teams' does (#2).
3. A QML test of the button, its item and what it opens, with a red drill by name (#3).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Ticked #1 2026-12-26 with this evidence: read live 2026-12-26 13:08 UTC on testpc1 (Teams 26334, OST Test 1 receiving OST Test 5's 1:1 call; slot cb1226v, leg T, read only: nothing in the menu pressed). The incoming toast's More options lists one item, "Go to Call settings"; no dialog opens; Accept is still there after Escape, and the call was then taken with audio (the slot's out/T-toastmore.json).

Built so far (#1066): the call card's More options (large, compact, with a forwarding header, and a second call's waiting card) holds one item, "Go to Call settings", which asks for Settings at Calls (Main opens it, shown, raised and activated); the call goes on ringing (card stays, nothing ignored or declined, Accept still there). A message's card and a missed call's keep "Go to Notification settings".

Ticked #3 2026-12-26 with this evidence: desktop/tests/tst_call_card_more.qml, 10 cases (six call cards, a message's and a missed call's card) pass in #1066's run (GitHub qml-tests: call_card_more, banner_keys, settings_view_rows, 3 of 3 files); red drill by name on the old banners: 8 of 10 fail (test_a_calls_more_options_goes_to_call_settings: Actual [Go to Notification settings], Expected [Go to Call settings]; the signal named no page).

#2 stays open: OST's button and item match Teams', but what Teams' item does is inferred from its name (the reading pressed nothing). Ticked when one press in Teams, on a call that rings anyway, shows Settings at Calls and the toast still ringing, and OST matches it.

Ticked #2 2026-12-31 with this evidence: the press was read in Teams (slot w1229, leg P, 2026-12-29 03:38 UTC, Teams 26334 on winpc, Test 5 calling Test 1). "Go to Call settings" pressed once on the ringing card: Teams' main window shows Settings at Calls (title "Chat | Settings | Microsoft Teams", its tab and heading "Calls"), and the card still rang 3 s later, Accept on it. OST does the same since #1066 (Main opens Settings at Calls, the card stays and rings on; tst_call_card_more.qml, tst_settings_view_rows.qml). Nothing is left: Done.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The incoming 1:1 call card has Teams' More options button with its one item, Go to Call settings, on every form of the card; it opens Settings at Calls and the call goes on ringing (#1066). Read in Teams 26334: the menu on 2026-12-26, the press on 2026-12-29.
<!-- SECTION:FINAL_SUMMARY:END -->
