---
id: TASK-1235
title: >-
  One click does one thing: the 40-odd places where an inner control's tap also
  fires the row or card around it
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T00:38:00Z'
updated_date: '2026-12-27T04:11:00Z'
labels:
  - bug
  - accessibility
  - qml
  - input
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A click on a control that sits inside a clickable row or card runs both actions when the inner TapHandler keeps the default gesture policy (TapHandler.DragThreshold). TASK-1217's check (tools/lint/qml_nested_taps.py) found 123 such places in 28 files; its baseline keeps new ones out, this task fixes the ones that do harm. The usual fix is gesturePolicy: TapHandler.ReleaseWithinBounds on the inner handler.

The places, worst first (desktop/qml, lines at 07b85002e):

1. A bot gets a reply or a link opens that nobody asked for: Conversation 5060, PostBody 116 (closing the card's response bar runs the hero card's tap); AdaptiveCard 668 (a column's action also runs the column set's).
2. The wrong place opens, a selection or a colour is lost: ActivityView 520 (Call or Chat also opens the entry); OneDriveView 1141 (a row's select circle clears the other selections); SettingsView 4050 (a swatch also picks the colour under the bar).
3. A file, folder or filter opens with the menu: SearchView 1513, ChannelFiles 212, FileActions 2223, OneDriveView 805.
4. A selection or the order is lost: OneDriveView 1221, 1227, 1229, 2109 (a row's tools reset the selection); ChatList 2734, 3357, 3465 (the reorder buttons open the chat or channel, or fold the team).
5. Two right-click menus at once: ChannelPosts 1096, 1472, 1807, 1843; PostThread 894, 1183, 1237, 1271; DiscoverView 687.
6. By touch only (a hover guard covers the mouse): CallsView 826, 852; EffectTile 125, 157; ChatList 3785, 3800.
7. A small extra action, or a fragile guard: OneDriveView 1172, 2040, 2052; SettingsView 6272; MeetingPeoplePicker 117; UrlPreviewCard 95, 104; ChannelPosts 1022, 1031, 1422, 1430; TitleBar 2060.

To judge, each with its reason:

8. The same value set twice: ChannelNotifyDialog 201, 202, 207, 208, 209; AiInterpreterModeDialog 130, 132.
9. Kept apart by code or geometry today: ActivityView 478; ChatDetailsPane 360; PersonalPeopleView 106; ChatList 2262, 2893, 3372, 3516, 3645; MenuPopup 814; WhoReacted 139; PreJoin 2071, 2100; the other ChannelPosts places.
10. The outer handler only moves the focus or starts a timer: ComposeBox (11 places); CallsDialPane 190; ShareFileDialog 256; the other ChatList places.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every place of groups 1 to 7 does one thing on one click (and one tap): the inner control's own action, never the row's or card's too; the touch-only ones of group 6 by touch as well
- [x] #2 Each of these places has a test that clicks the inner control and checks that the outer action didn't run, and that the outer one still runs beside it; each red without its fix
- [x] #3 tools/lint/qml-nested-taps-baseline.json shrinks by exactly the places fixed, and by nothing else
- [x] #4 Groups 8 to 10 are judged place by place: fixed, or listed here (or marked '// nested-tap: <why>' at the place) with the reason why both handlers may act
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Go through the places the nested-tap check lists, group by group, and give the inner control the click where both handlers did something.
2. Test each one in the real component, by mouse and by touch, on both Qt versions.
3. Take each fix back alone and see its test fail.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: 54 handlers in 23 files take the click for themselves (gesturePolicy: TapHandler.ReleaseWithinBounds). Three of them sit on an Item over their Text, which would give the press back inside a list otherwise (OdslCards 336, OneDriveView 1172 and 2040). Every inner control of groups 1 to 7 does its own thing only; the row or card around it still works right beside it. The baseline went from 123 to 79.

Also in adaptive cards: every action and input, so that a button in a card with an action of its own is one action too.

Tests: tst_nested_taps_cards, _media_cards, _files, _right_click, _touch_and_list and _controls (one click, double click, long press, drag away, and touch without a pointer for group 6), tst_nested_taps_drags (a drag that starts on a card in a message list scrolls the list and runs nothing, by mouse and by touch, for ten kinds of card; a click or tap that stays runs it once). They share NestedTapCase.qml.

Red without its fix: 57 changes taken back one at a time (the 54 handlers, and the 3 Items on their own) on Qt 6.10.2, and each turned a test of its own component red, and none of another's. Without them all 180 QML test files were green, and this task's seven passed ten times in a row.

Two places of group 7 already do one thing without a change, shown by the same tests, so they keep their handlers and their place in the baseline: OneDriveView 2052 (the folder opens and the list is gone before the row's handler acts), UrlPreviewCard 104 (the card's handler leaves out the corner with Remove).

The other 77 places in the baseline, judged one by one:
- The outer handler leaves out the inner control's place itself: ActivityView 478, ChatDetailsPane 360, ChatList 2262, 2893, 3372, 3516, 3645, MenuPopup 814, PersonalPeopleView 106, WhoReacted 139.
- The two areas don't overlap: PreJoin 2071 and 2100 (the arrow lies beside Join, the menu's rows lie below the arrow).
- ChannelPosts, 22 places: the list's own handler (772) acts only while a reply box has the focus, and only beside the posts' cards.
- ChatList, 25 places with the handler at 776: both may act. It runs only while a chat or team is being reordered, and a click anywhere in the list is meant to end that; the control clicked does its own thing as well.
- The outer handler only puts the focus into the text box: ComposeBox, 9 places; CallsDialPane 190; ShareFileDialog 256.
- The same value is set twice: ChannelNotifyDialog 201, 202, 207, 208, 209; AiInterpreterModeDialog 130, 132.

Qt versions differ here: on 6.11 the green-screen swatch (SettingsView 4050) did one thing without a change, on 6.10, which CI uses, it also took a colour from the preview. So the new test files were run on 6.10.2 as well as on 6.11.2.

The check itself (tools/lint/qml_nested_taps.py): a condition like `a || b && c` and a conditional `a ? b : c` no longer count as proof for their last part, with a test each. The findings in the tree stayed the same.

Not tried in the running app; the tests use the real QML files with stand-in backends.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A click or tap on a button, link or check mark inside a clickable card or row runs only its own action.

- 54 handlers in 23 QML files take the click for themselves; the nested-tap baseline goes from 123 to 79, each place that stays with its reason in the notes.
- A list still scrolls from such a card, by mouse and by touch.
- Seven new test files; every fix taken back alone turns its own test red. Green on Qt 6.10.2 and 6.11.2.
- Not tried in the running app.
<!-- SECTION:FINAL_SUMMARY:END -->
