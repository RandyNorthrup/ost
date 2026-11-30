---
id: TASK-0404
title: >-
  Menus and flyouts as Teams: kept inside the window, Teams' placement, channel
  row menu items, Esc and focus, title bar flyouts close
status: Done
assignee:
  - '@t404'
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-11-30T07:32:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).

Built so far: MenuPopup.qml takes the focus and handles Esc, arrows and Tab when it gets the focus (TASK-0370), and its rows, separators and submenus are Teams'; ChannelMenu.qml was measured on 2026-11-09 (row menu with See new posts at top and Recommend / Stop recommending for owners); the title bar's profile flyout (TitleBar.qml menu) and Settings and more (moreMenu) are plain items toggled by their buttons. Outside clicks already close MenuPopup menus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 C-07: A ··· menu that doesn't fit below its row (chat list near the window's bottom) opens above it as Teams does, so every item (Leave, Hide) can be reached, checked side by side
- [x] #2 C-08: Chat list row and message ··· menus line up with their button the way Teams does (start-aligned, opening toward the conversation), checked side by side
- [x] #3 C-09: A channel row's ··· menu has Teams' current items: Open in new window | Mark as unread, Manage notifications, Move to section, Hide | Edit channel, Manage channel, Copy link, Get email address, Workflows | Archive channel, Delete channel (no See new posts at top or Recommend items there), checked side by side
- [x] #4 C-10: Menus and cards opened with the mouse (a channel row's ···, a calendar event's card) take the keyboard focus and close on Esc, and switching apps moves the focus into the new app instead of leaving it in a hidden view, checked side by side
- [x] #5 C-11: The profile flyout and Settings and more close on Esc and on a click anywhere else, as Teams does, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams (bundles 26304 on linuxlt; Teams web as OST Test 3 over CDP): ··· menu placement, channel row items, Esc / focus, app switch focus, event card Esc.
2. Shared fix in MenuPopup: Fluent placement (openFor/openAt), margins 0, close when its view is hidden.
3. ChatList: anchored row menus, row taps not firing for their ···; ChannelMenu listRow items; MessageHost ··· start-aligned.
4. TitleBar flyouts as Popups (TitleFlyout); calendar cards take focus; Main.focusApp on app switch.
5. --flyouts-test harness, MenuKeysTest check, spec + docs; live on testpc2 vs Teams web shots.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams research (2026-11-29): Teams web as OST Test 3 in my headless Chrome on linuxlt (CDP 9605), 1280x680, Fluent popover rects:
- chat row More chat options (button 340,603 24x24): popover 340,278 h325, data-popper-placement top-start (bottom at button top); a row that fits: bottom-start, top at button bottom, x at button left, no gap.
- message More options (627,393): popover 627,48 top-start; channel row More channel options: top-start at button left.
- click opens with focus on the first item; Esc closes, focus back on the ··· button.
- channel row items (web, member): Manage notifications, Move to section, Hide | Manage channel, Copy link, Get email address, Workflows (no posts order, no Recommend). Bundle 282015: enableReverseScrollMessageList is passed only by the header; enableSetChannelRecommendation only for TrinityChannelsTab (Manage team ▸ Channels). Desktop adds Open in new window and Mark as unread (auditC).
- switching apps moves focus into the app (Chat: chat list row; Calendar: grid slot; Activity: first item; Calls: dial box).
- calendar event card takes focus (an invitation: Add a message box); Esc closes it and focus returns to the event tile.
Causes: MenuPopup had no anchored placement and Qt margins -1 (menus ran off the window); hosts end-aligned menus; ChannelRow/TeamRows TapHandlers also fired for their ··· click (opened the channel, ChatList.forceActiveFocus took the keys from the menu; a team ··· folded the team); ChannelMenu row used the old 2026-11-09 list; TitleBar menu/moreMenu were plain items; calendar details/personalPeek Popups had no focus; nothing moved focus on app switch.

Live (testpc2 WSLg, OST Test 3, ghbuild harness binary of main bf36ca13 + this branch's QML via OST_QML_DIR, own XDG_CONFIG_HOME, mic ost_t404_mic): --flyouts-test 38 ok / 0 FAIL (placement unit cases, test menu above/below, close with hidden view, Settings and more + profile flyout Esc/outside click/toggle, channel row ··· with keyboard without opening the channel and Teams' items, above its button near the list end, switch to Calendar closes it and focuses Calendar, event card focus + Esc + focus back on the tile, Chat focus, bottom chat row ··· above its button). --menu-keys-test 81 ok / 0 FAIL (incl. the new message ··· placement check; one earlier run had 2 flaky FAILs while another window was active, rerun clean, main's QML 80/0 as control). Red drill (main's MenuPopup + CalendarView): 13 FAIL. On-screen shots (--flyouts-hold) compared with the Teams web shots: chat row menu above its ···, start-aligned; channel row menu items and placement; profile flyout.
Not changed (follow-up material): a tall event card can run past the window's bottom at 680 px (card placement predates this task); ChannelWindow's own More channel options keeps the 2026-11-09 list.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Menus and flyouts now behave as Teams' (auditC C-07..C-11).

Cause: MenuPopup had no anchored placement, and Qt's default margins (-1) let menus run off the window. The hosts end-aligned the chat row and message ··· menus. A channel row's (and a team row's) own TapHandler also fired for a click on its ···, so the channel opened and the chat list took the keyboard back from the menu. The channel row used the 2026-11-09 item list. The title bar's profile flyout and Settings and more were plain items. The calendar cards never took the focus, and nothing moved the focus on an app switch.

Changes:
- MenuPopup (shared): openFor(item) / openAt(item, x, y) with Fluent's below-start, top-start when only above fits, end-aligned at the window's right, kept in the window (fluentPlace); margins 0 for every menu; a menu closes when the view its button is in is hidden.
- ChatList: chat and channel row ··· menus open anchored (a right-click at the point); row taps ignore clicks on their ··· (a position check), which also stops a team's ··· folding its team. ChannelMenu.listRow has Teams' row items (Open in new window | Mark as unread, Manage notifications, Move to section, Hide | Edit channel, Manage channel, Copy link, Get email address, Workflows | Archive channel, Delete channel; no posts order or Recommend).
- MessageHost: the ··· menu is start-aligned under its button (end-aligned at the window's right).
- TitleBar: Settings and more, Feedback ▸ and the profile flyout are Popups (TitleFlyout): Esc and a press elsewhere close them, the button toggles them, and they take the keyboard.
- CalendarView: the event cards take the keyboard (an invitation's in its message box); Esc closes them and the focus goes back to the tile.
- Main.focusApp: switching apps moves the keyboard into the new app unless the switch already put it there.
- Specs: chat-list-and-header §5.5 note and new §5.8, settings-and-more, the calendar card; docs/desktop.md --flyouts-test.

Tests: --flyouts-test 38 ok / 0 FAIL and --menu-keys-test 81 ok / 0 FAIL live on testpc2 (OST Test 3); red drill 13 FAIL. Compared side by side with Teams on the web (same account) and the audit's Teams desktop shots.

Unverified: Teams desktop itself wasn't driven in this session (its Esc and outside-click behaviour and the desktop-only row items come from the 2026-11-29 audit on winpc). A tall event card can still pass the window's bottom (older card placement, not changed here).
<!-- SECTION:FINAL_SUMMARY:END -->
