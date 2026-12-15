---
id: TASK-0742
title: >-
  Calendar card shows no buttons since TASK-0636: Join, Chat, Accepted, Recap,
  Edit and More
status: Done
assignee: []
created_date: '2026-12-12T07:10:00Z'
updated_date: '2026-12-15T04:07:00Z'
labels:
  - calendar
  - card
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
No calendar card in OST has shown its button row since TASK-0636 (6a33fc370, 2026-12-08; main only, after v0.5.0): no Join ▾, Chat, Accepted ▾, Recap, Edit/Delete or More on any card. The row (CalendarView's peekButtons Flow) was visible while children.some(c => c.visible), but an item's visible reads false while its parent is hidden, so the row, hidden for the card's first (empty) event when the popup was built, never came back. Confirmed with a 10-line QML file under offscreen qml6; join_url itself was set (the event page's eventOptions call got it). Found in the calendar audit: Teams 26334's card for "OST audit meeting" (a Teams meeting made through Graph) is 389 x 148 with its button row 12 under the organizer line: Join (80 x 32, left corners round) and its ▾ (24), Chat 81 x 32 and More options 32 x 32 (outlined #D1D1D1, 14/600, 8 apart); OST's was about 389 x 105 with no buttons. Measured 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP) as ost-test2, 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The card shows its button row and buttons whenever their conditions hold, whatever card was shown before
- [x] #2 A harness regression test shows a card with a join link, then one without buttons, then the first again, and checks the row and Join are visible (fails on the old binding)
- [x] #3 Join on a Teams meeting's card opens that meeting's pre-join, and Chat opens its chat, live
- [x] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Cause: the card's button row (peekButtons Flow) was visible: children.some(c => c.visible), and a child's visible reads false while its parent is hidden, so once the row was hidden (the card's first, empty event) it latched false (shown with a 10-line QML file under offscreen qml6).
Fix (4b82a6887): the row's visible is the buttons' own conditions, (teamsMeeting && !canceled) || recap || answered invitation || organizer || canceled invitation || More items; Join and Chat show on teamsMeeting && !canceled. Inside #361's lazy card the row, Join and Chat are reached through details.buttonsRef / joinRef / chatRef. 9aa6f9d82: a canceled meeting's card shows only Remove event, as Teams 26334.
Test (AC #2): --cal-test --cal-card-test shows a Teams meeting's card, a plain event's (no buttons), the meeting's again and a canceled meeting's, and checks row/Join each time: CALTEST card-buttons PASS [{row,join},{!row,!join},{row,join},{row,!join}]. On the old binding the third card's row stays hidden (the latch above), so it prints FAIL.
Live (AC #3, cal13 = this branch at a9d66be57, testpc2 WSL as ost-test2, QML disk cache off, 2026-12-13 17:34-17:36 UTC / 09:34-09:36 PT): --cal-card-join='OST audit invite open' pressed the card's Join: the pre-join opened for that meeting (CALTEST card-join true "OST audit invite open" true; closed with Cancel, nobody joined); then Chat: rail chat, current chat "OST audit invite open", a 19:meeting_ id (CALTEST card-chat chat ... true). card-buttons PASS in the same run.
Compared (AC #4) with Teams desktop 26334 on testpc2 as ost-test2 at 1600 x 852 (Teams' theme only through teams_theme.sh), Dark and High contrast so far: Teams t3d_card_open / t3h_card_open 2026-12-12 10:14-10:20 UTC; OST cal13 f8d_card3 / f8h_card2 2026-12-13 17:51-18:01 UTC (09:51-10:01 PT). The row sits where Teams' does: Join 80 x 32 with its ▾ 24 and Chat 81, 8 apart, outlined #666666 in Dark as in Teams. The colour differences left (RSVP icons coloured in Dark/HC, HC button fill, message box focus on open) are TASK-0777. Teams' Light card (t2_card_open, 2026-12-12 08:01 UTC) has the same row geometry with #D1D1D1 borders. OST's Light card with the fix has no screen capture yet (the harness's window grab misses the popup), so AC #4 stays open until a wslshot capture in the calendar agent's 2026-12-13 23:35 UTC lock window. Screenshots are kept by the calendar agent.

Light (AC #4), 2026-12-14 11:26-11:28 UTC (03:26-03:28 PT), cal13 (this branch) in testpc2's WSL as ost-test2, 1600 x 852, wslshot grabs f16l_card3 (the invitation 'OST audit invite open') and f16l_card5 (the meeting 'OST audit meeting', you organize): the button row as Teams' Light card (t2_card_open, 2026-12-12 08:01 UTC): Join with its ▾ and Chat (and the organizer's …), #D1D1D1 edges; the invitation's RSVP row Accept, Decline, Tentative under its message box. (--cal-cards opens a card without its tile, so it sits at the grid's top; the card's place is #527's.) The message box takes the focus on open in this build; TASK-0777 (#575) puts it on Tentative as Teams. Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The calendar card shows its buttons again (Join ▾, Chat, RSVP, Recap, Edit, More) whatever card came before: the row's visibility is the buttons' own conditions instead of children.some(), which latched false. A canceled meeting's card shows only Remove event, as Teams. A harness regression test (--cal-card-test) and a live card Join/Chat check (--cal-card-join) cover it; Dark/HC colour differences left are TASK-0777.
<!-- SECTION:FINAL_SUMMARY:END -->
