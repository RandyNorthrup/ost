---
id: TASK-1095
title: New meeting can be filled in and sent with the keyboard alone, in Teams order
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T11:43:00Z'
updated_date: '2026-12-26T11:24:00Z'
labels:
  - parity
  - accessibility
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' New meeting form (26334, read on testpc1 on 2026-12-24 by the TASK-0857 keyboard walk) is filled in and sent with the keyboard alone: from Add title, Tab moves through Invite required attendees, Response options, the date and time button, Open scheduler, Add a room or location and the Teams meeting switch into the event body, then on to the form's buttons. In the body, Tab and Ctrl+Tab type a tab (the focus stays), Shift+Tab goes back to the Teams meeting switch, and F6 goes to the window's next region.

OST's MeetingForm.qml has no Tab chain at all: measured offscreen on 2026-12-24, every one of its seven text fields (Add title, Add required attendees, Start time, End time, Add channel, Add location, the body) has activeFocusOnTab false and no other control is tabbable, so 8 Tabs from Add title leave the focus in Add title; in the body Tab types a tab and Shift+Tab stays there. Nobody can reach the attendees, the date, the switches or Send without a pointer.

Make the form's order Teams' (title, attendees, response options, date and time, location, the Teams meeting switch, the body, then the buttons), for every control OST has. Keep the change in one place: Tab properties on the existing controls (activeFocusOnTab, KeyNavigation where the visual order differs), no reshuffling of the layout. TASK-0857's lint rule covers single pointer-only buttons; this is the whole form's order, which that rule can't see.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 From Add title, Tab reaches in Teams order every field and control the form shows (title, attendees, response options, date and time, location, the Teams meeting switch, the body, then the form buttons) and Shift+Tab walks the same chain back
- [x] #2 Dropdowns, switches and buttons in the chain show a visible focus ring and work with Space and Enter
- [x] #3 In the body, Tab and Ctrl+Tab type a tab and keep the focus, Shift+Tab goes to the previous control in the chain, and F6 and Shift+F6 stay the window region keys
- [x] #4 A picker or popup opened from the chain closes on Esc without closing the form, and the focus goes back to the control that opened it
- [x] #5 One QML test walks the whole chain forwards and backwards with real key events and fails when a visible, operable control of the form is not in the chain
- [x] #6 Each part has a red drill judged by drill-verdict: a control left out of the chain, a wrong order, the body Shift+Tab, Esc in a popup
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Mark each control of the Teams form as a stop (tabStop) and build the chain from the tree: the fields, the body, then the format buttons, the form's buttons, tabs, command bar and pane; the calendar picker last.
2. Handle Tab and Shift+Tab on the form's root (stops keep activeFocusOnTab off, so Qt doesn't take Tab first); the body keeps Tab and Ctrl+Tab and gives Shift+Tab back.
3. A focus outline and Enter/Space on every stop, once a press and not while off (key_press.mjs); Accessible.focusable on each.
4. The date picker and time list by keyboard, taking the focus only when opened by key; Esc closes only the list.
5. tst_meeting_form_tab_chain.qml and key_press.test.mjs, and a red drill per part.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-24 whole-window probe (GitHub run 51577411587, no account): Tab from Add title left the form for the title bar and then the sign-in page, which lies over the window when nobody is signed in; Tab follows the item tree, not what is on top. When checking the form in the window, the view covered by a page on top must be disabled or out of the chain (the web view side has a task of its own).

2026-12-26 (calendar agent), PR #1043 (open): the form's Tab order as tabChain() (every shown stop marked tabStop), the body's Tab, Ctrl+Tab and Shift+Tab, a focus outline with Enter and Space on each button, switch and list, the date picker and time list by keyboard, Esc in a list closes only it. Not read in Teams (coordinator: as they show, noted here): the order of what follows the body. OST puts the format buttons, Add an agenda, Send or Save, Close, the header's tabs, the command bar and the options pane there, as they show, and the calendar picker last before the title. Nothing ticked until it merges.

Built so far (#1043, 2a62b54f3 plus b2039d193 after the coordinator's review), for each criterion:
- #1: tabChain() in Teams' order (title, attendees, Optional, the dates and times, All day, the suggested times, Recurrence, Add channel, the place, Add location, Online meeting, the body), then the format buttons, Add an agenda, Send or Save, Close, the header's tabs, the command bar and the options pane, the calendar picker last; Shift+Tab the same chain back. Tests: test_tab_goes_through_the_form_in_teams_order, test_the_chain_both_ways_reaches_every_control, test_with_attendees_and_a_place_every_control_is_on_the_chain. OST's Teams form shows no Response options (only Outlook's page has them), so there is none on the chain.
- #2: a 2 px outline on every button, switch, list, link and chip remove; Enter and Space work them, once a press (key_press.mjs's acts(): a held key's repeats do nothing) and not while the button is off. Tests: test_buttons_switches_and_lists_show_a_focus_outline, test_space_and_enter_work_switches_buttons_and_lists, test_a_button_turned_off_while_focused_takes_no_more_keys, key_press.test.mjs. Every stop has a role, a name and Accessible.focusable (checked in both chain tests).
- #3: in the body Tab and Ctrl+Tab type a tab, Shift+Tab goes to Online meeting, F6 and Shift+F6 stay the window's. Test: test_the_body_keeps_tab_and_gives_back_shift_tab.
- #4: the date picker, the time list, the menus and the people and channel suggestions close on Esc, the form stays, the focus goes back to the opener. Test: test_esc_closes_a_list_not_the_form (and the keyboard pick tests).
- #5: test_the_chain_both_ways_reaches_every_control walks it both ways with real key events and fails on any visible, operable control off the chain.
- #6: red drills, each judged by drill-verdict: left-out (Add location without tabStop) 3 of 9; wrong-order (format buttons before the body) 4 of 9; body-shift-tab 3 of 9; esc-popup 5 of 9 (on 2a62b54f3); on b2039d193 the same four again RED (3, 4, 3 and 5 of 10), plus not-focusable 1 of 10, bb-no-gate 1 of 10 and fbt-no-gate 1 of 10, and in node the repeats and bb-no-gate drills.
Nothing left open: #1 to #6 tick on this once it merges, and the task can be finished at the collection.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new meeting can be filled in and sent with the keyboard alone, in Teams' order. PR #1043 has six commits: 2a62b54f3; b2039d193 after the coordinator's review; 0d8241925 after Codex's three findings; 85acc98e7 after the coordinator's second review and Codex's second look; 2a3f8e525 (an added tab's keys, Codex) and 1c6c6c38e (the date picker's arrows outside its range) after their third.

- #1: tabChain() follows Teams' order:
  - The title, attendees, Optional, the dates and times, All day, the suggested times, Recurrence, Add channel, the place, Add location, Online meeting and the body.
  - Then the format buttons, Add an agenda, Send or Save, Close, the header's tabs, the command bar and the options pane, with the calendar picker last.
  - Shift+Tab goes the same chain back.
  - With another tab open (Scheduling Assistant) or an invitation shown, the chain keeps the header, the tabs, the bar and the pane, and the open page's own stops come after the tabs. These include Qt's activeFocusOnTab items, such as an invitation's Show/Hide meeting info. Two zero-size marks hand Qt's Tab out of them back to the chain.
  - Tab and Shift+Tab out of the form's own menus go on along the chain from the menu's opener (MenuPopup's tabOut).
  - An added tab's keys do what its click does: Return, Enter and Space open the open tab's chevron menu (else the tab), and the Menu key or Shift+F10 open its right-click menu at the tab's lower left corner.
  - The menus inside a modal dialog are left out on purpose: the recurrence dialog's unit menu and the response note's menu. Their Tab stays in the dialog on Qt's chain, and tabStep does nothing when the focus is outside the form.
  - Tests: test_tab_goes_through_the_form_in_teams_order, test_the_chain_both_ways_reaches_every_control, test_with_attendees_and_a_place_every_control_is_on_the_chain, test_another_tab_keeps_the_keyboard_on_the_chain, test_tab_out_of_every_menu_goes_on_along_the_chain, test_a_dialogs_menu_keeps_tab_in_the_dialog, test_an_invitations_own_stops_are_on_the_chain, test_a_meeting_pages_own_stops_are_on_the_chain, test_an_added_tabs_keys_do_what_its_click_does.
  - Response options: Teams' form shows none (Outlook's page has them), and neither does OST's, so none is on the chain (coordinator, 2026-12-26).
  - The order after the body was not read in Teams: it follows the order shown.
  - The same tests run on main (69fa43c13) passed 4 and failed 14. In an invitation, main's Tab only went between Hide meeting info and the calendar grid's selected slot behind the form.
- #2: a 2 px outline on every button, switch, list, link and chip remove.
  - Enter and Space work them once per press, and not while they are off.
  - A chip removed by key gives the focus to its field.
  - Tests: test_buttons_switches_and_lists_show_a_focus_outline, test_space_and_enter_work_switches_buttons_and_lists, test_a_button_turned_off_while_focused_takes_no_more_keys, test_a_chip_removed_by_key_gives_the_focus_to_its_field, key_press.test.mjs (a held key's repeats; every stop's keys through acts()).
  - Every stop has a role, a name and Accessible.focusable (both chain tests).
- #3: in the body, Tab and Ctrl+Tab type a tab and keep the focus. Shift+Tab goes to Online meeting. F6 and Shift+F6 stay the window's. Test: test_the_body_keeps_tab_and_gives_back_shift_tab.
- #4: the date picker, the time list, the menus and the people and channel suggestions close on Esc. The form stays, and the focus goes back to the opener. Test: test_esc_closes_a_list_not_the_form.
  - A date picker opened by keyboard keeps its keyboard day on the month shown when the month is moved by mouse: the same day number, else the month's last day. Go to today sets today. A day the mouse moved outside the date range still moves back with the arrows: only a step that leaves the range is refused, and Enter outside it picks nothing. Tests: test_the_keyboards_day_follows_the_month_shown, test_the_arrows_bring_a_day_outside_the_range_back.
- #5: test_the_chain_both_ways_reaches_every_control walks the chain both ways with real key events. It fails on any visible, operable control that is off the chain.
- #6: red drills (drill-verdict), run on the tree of 85acc98e7 before one let in a helper became var. Failed tests out of 19:
  - no-guard 6, esc-popup 6
  - wrong-order 4, body-shift-tab 4
  - left-out 3, chain-hidden 3
  - page-part 2, page-marks 2
  - 1 each: page-place, date-follow, today-cursor, tabout-ignored, menu-forgotten, chip-focus, fwd-chip-focus, not-focusable, bb-no-gate, fbt-no-gate
  - In node: the repeats and bb-no-gate drills.
  - On 1c6c6c38e, each 1 of 21 and only on its test: tab-keys-open (the keys back to opening the tab), tab-menu-key (the Menu key and Shift+F10 open nothing), range-dead (the old range check: Dec 17 where Dec 18 was right).
  - On 2a62b54f3 the first four drills failed 3, 4, 3 and 5 of 9.

Local runs on 1c6c6c38e:
- tst_meeting_form_tab_chain: 21 passed.
- The 24 related QML files (calendar, meeting, menus, popups, keyboard): all passed.
- Node: 816 passed.
- quick-check: passed at each commit. qml-delta: [unqualified] 972 → 963.
- qml_keyboard: none above the baseline. MeetingForm's pointer-only buttons went from 69 to 64.
<!-- SECTION:FINAL_SUMMARY:END -->
