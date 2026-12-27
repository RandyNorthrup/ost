---
id: TASK-1110
title: Tab reaches every region of the window, in the order Teams uses
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-24T16:09:00Z'
updated_date: '2026-12-27T23:57:00Z'
labels:
  - a11y
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the TASK-1097 keyboard walk (2026-12-24). In OST, Tab never leaves the app bar and title bar: at start it cycles Collapse app bar, Settings and more, Your profile, Chat (4 stops); with a chat open it adds one message row and an empty stop on the window root; in the calendar it adds the day header and one event. Search, the chat list, the list header, the conversation header, the rest of the messages, the compose box, the calendar toolbar and grid are never reached by Tab. Shift+Tab retraces the same loop. The expected order is Teams' walk of 2026-12-24 (testpc1, ost-test1; TASK-1097).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 From start, Tab reaches Search, the app bar, the chat list (one stop, arrows inside), the list header and, with a chat open, the conversation header, the messages (one stop) and the compose box, in Teams' order of 2026-12-24 (TASK-1097)
- [ ] #2 Shift+Tab visits the same stops in reverse, and no Tab lands on an item without a name (the window root)
- [ ] #3 In the calendar, Tab reaches the toolbar, the grid and its events, in Teams' order
- [ ] #4 A test walks Tab and Shift+Tab from start, with a chat open and in the calendar, and fails if any region is missing or the order differs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Tab from a message and in the message box (built in #1005: Tab moves on to the box or past the messages, Ctrl+Tab does nothing, Tab leaves a list item).
2. The whole window from start: Search, the app bar, the chat list (one stop, arrows inside), the list header and, with a chat open, the conversation header, the messages (one stop) and the message box, in Teams' order of 2026-12-24; Shift+Tab the same in reverse, never the window root (#1, #2).
3. The calendar: the toolbar, the grid and its events in OST's own tested order, Teams' measured readings as the evidence where Teams has no order (#3).
4. One test walking Tab and Shift+Tab from start, with a chat open and in the calendar, red when a region is missing or out of order (#4).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Task check 2026-12-25: status was To Do, but work is under way. Branch task-1110-tab-regions (3e2efafbd, 4 commits on main 3e65df624, not pushed yet): Tab from a message never drops the keyboard; a QML test of Tab in the compose box; the harness's --compose-tab-test. So In Progress. Nothing ticked. The PR comes after test-infra's Teams readings of 2026-12-25 (calorder2 19:55 UTC for #3, compose2 20:36 UTC for #1), which give Teams' order to test against.

Built so far (#1005, on task-1110-tab-regions, rebased on main 4b74dab83): Tab from a message never drops the keyboard: it moves on to the message box or, where a chat has none, past the messages. In the message box Ctrl+Tab and Ctrl+Shift+Tab do nothing, as in Teams, and Tab in a list item leaves the box. Tests: tst_compose_tab.qml (ComposeTab), tst_conversation_tab.qml (ConversationTab), and the harness's --compose-tab-test (a real Tab in the real message box). Nothing ticked: #1, #2 and #4 (the whole-window walk from start, and its test) aren't built yet; #3 has no Tab test of OST's calendar yet.

Proof at ce36719b0 (the same commits before the rebase, range-diff all "="): qml-tests run 51851485101 BASE OK (642 ran, 0 failed); qmllint run 51851993987 green. Drills, each RED at its own assert:
- g1 (no fallback past the messages + Ctrl+Tab as Tab), run 51857616968: ConversationTab::test_tab_from_a_message_with_no_box_goes_past_it and ComposeTab::test_ctrl_tab_does_nothing ("Ctrl+Tab: still in the message", tst_compose_tab.qml:97).
- g2 (Tab types a tab character), run 51857777510: ComposeTab::test_tab_leaves_the_message_for_the_toolbar (:72) and test_a_list_item_is_no_trap ("Tab: the toolbar", :130).
- g3 (focusCompose always yes + Ctrl+Shift+Tab as Shift+Tab), run 51862584972: test_tab_from_a_message_with_no_box_goes_past_it and test_ctrl_tab_does_nothing ("Ctrl+Shift+Tab: still in the message", :100).
The compose agent's local drills before (D1/D2 RED at no_box, D5/D6 at test_ctrl_tab_does_nothing, D7/D8b at test_a_list_item_is_no_trap; logs ~/.cache/ost-agents/compose/t1110) agree.

Teams, compose2 (test-infra, 2026-12-25, testpc2): in Teams' editor Tab in a list item nests it, where OST's Tab leaves the box (nesting is a compose task of its own, the compose agent's); the mention picker's Tab picks; Ctrl+Tab and Ctrl+Shift+Tab in the empty box do nothing.

Teams, calorder3 (test-infra, 2026-12-25 21:05 UTC, testpc2, OST Test 5, Teams 26334, Work week, one event; ~/.cache/ost-agents/testinfra/pt2/calorder/calorder3.jsonl): from the app bar's Calendar button, Tab enters the Outlook frame and cycles only its left pane (12 stops: jump link, Show all, Date selector, month button, 2 unnamed arrows, Sunday, Expand mini-month, Add calendar, My calendars, Deselect all, option Calendar), repeating from stop 2. Shift+Tab: five Teams controls (profile, Settings and more, search, Back, Collapse app bar), the frame body, then the left pane in reverse. F6: the frame body only; Shift+F6: search, frame body. Teams' main toolbar (Today, New event, the view switch), the week grid and the event are never reached by Tab or F6 there. The coordinator's reading of #3: OST keeps reaching the toolbar, the grid and its events (equal or better); Teams' left-pane-only cycle is a keyboard gap, not copied. Where Teams has no order, #3 is met by OST's own tested order, with "Teams: not reachable, measured 26334" as its evidence.

calorder4 (2026-12-25 23:33 UTC): INVALID, no order read (its picker took the date picker's grid for the calendar's); repeated as calorder5 (2026-12-26 00:31-00:50 UTC). Its reading goes into these notes afterwards.

calorder5 (2026-12-26 00:31 UTC, testpc2, Teams as OST Test 5): INVALID, start pick failed (the event was out of view, no grid found), no order read; retry calorder6 2026-12-26 05:15 UTC.

Reading only, from the calorder6 slot (2026-12-26 05:16 UTC, a Windows test PC, Teams 26334, Work week, one event). Tab from the calendar toolbar's 'Go to today' moved once to 'Hide navigation pane' and stayed there for the other 29 presses. Shift+Tab moved once to 'Expand to see more New options' and stayed there for 29. In the grid, ArrowDown moved from half hour to half hour, and ArrowRight stayed on Friday, the last column of the Mon–Fri week. Tab from the grid went to the event. This is not Teams' order yet: 29 presses on one stop can be a focus trap in Teams or a key the test tool lost, and calorder3 (above) saw Tab cycle the left pane's 12 stops from another start. Either way OST doesn't copy a trap. The decision stands: the toolbar, the grid and the events are all reachable by Tab, so #3 can be built and tested on that basis; Teams' exact order is still to be read.

State check 2026-12-26 (main babc5d5f7): In Progress is the true status. #1005 is on main (merged 2026-12-26 00:27 UTC): Tab from a message and in the message box, with its tests. Nothing is ticked because no criterion is proven yet: #1 and #2 need the whole-window Tab walk from start, #3 a Tab test of OST's calendar (toolbar, grid, events; built on reachability, see the calorder6 note), and #4 the test that walks all of it.

In work 2026-12-27, the calendar's part (#3), not on main yet: Tab walks the calendar's toolbar, side pane and grid, with a test of its own (tst_calendar_tab_walk.qml, 10 cases, and tst_calendar_toolbar_names.qml, 4, both green on Qt 6.11 and 6.10). #3 stays open: Teams' own order in the calendar has no valid reading yet; the next slot for it is cal1227, 2026-12-28 12:30 UTC.
Correction: the Teams order #1 names is not in TASK-1097, which has no Teams readings. It is in the readings of 2026-12-24 (S2 and teamsorder).
Still to build: #1, #2 and #4, the whole window from start.

Built so far (#1208): the calendar's part of the walk. Tab goes through the whole calendar page: the toolbar as one stop (Left and Right along the buttons that show, Home and End to the ends, Enter or Space presses; it starts on Today, where F6 lands), the side pane's Date selector, the months' arrows and Expand mini-month, Close in split view, the grid and its events; Shift+Tab the same way back. Tests: tst_calendar_tab_walk.qml (10 cases) and tst_calendar_toolbar_names.qml (4), green on Qt 6.10 and 6.11. #3 stays open until Teams' own order in the calendar has a valid reading: slot cal1227b, 2026-12-28 16:30 UTC. Still to build: #1, #2 and #4, the whole window from start.
<!-- SECTION:NOTES:END -->
