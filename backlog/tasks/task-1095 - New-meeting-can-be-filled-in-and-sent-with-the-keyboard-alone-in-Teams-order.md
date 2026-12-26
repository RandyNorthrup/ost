---
id: TASK-1095
title: New meeting can be filled in and sent with the keyboard alone, in Teams order
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T11:43:00Z'
updated_date: '2026-12-26T10:56:00Z'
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
- [ ] #1 From Add title, Tab reaches in Teams order every field and control the form shows (title, attendees, response options, date and time, location, the Teams meeting switch, the body, then the form buttons) and Shift+Tab walks the same chain back
- [ ] #2 Dropdowns, switches and buttons in the chain show a visible focus ring and work with Space and Enter
- [ ] #3 In the body, Tab and Ctrl+Tab type a tab and keep the focus, Shift+Tab goes to the previous control in the chain, and F6 and Shift+F6 stay the window region keys
- [ ] #4 A picker or popup opened from the chain closes on Esc without closing the form, and the focus goes back to the control that opened it
- [ ] #5 One QML test walks the whole chain forwards and backwards with real key events and fails when a visible, operable control of the form is not in the chain
- [ ] #6 Each part has a red drill judged by drill-verdict: a control left out of the chain, a wrong order, the body Shift+Tab, Esc in a popup
<!-- AC:END -->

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
