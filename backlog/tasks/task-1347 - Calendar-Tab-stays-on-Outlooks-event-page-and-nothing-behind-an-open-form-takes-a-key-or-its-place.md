---
id: TASK-1347
title: >-
  Calendar: Tab stays on Outlook's event page, and nothing behind an open form
  takes a key or its place
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-27T20:42:00Z'
updated_date: '2026-12-27T21:07:00Z'
labels:
  - calendar
  - keyboard
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On Outlook's event page Tab and Shift+Tab do nothing from the title, where the page opens (since TASK-1095: the form's handlers take both keys, and the page has no Tab order). With the keys simply passed on, Tab goes to the calendar behind the page. In 0.6.9 it does so from the form of an event of yours: Down and Enter there open a new event in the form, and what was typed in it is gone without a question (offscreen test of v0.6.9). The form is also reused without a question when a meeting is scheduled from a chat, a channel or a link while it holds changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 On Outlook's event page Tab and Shift+Tab go from the title through the page's own stops, round and round, and from the app bar into the page, never to the calendar behind it; a test per direction on Qt 6.10 and 6.11, with a red drill
- [x] #2 The page passes on the keys it doesn't use (Ctrl+Tab), with a test
- [x] #3 While a form or page lies over the calendar, the grid, its events, the toolbar, the side pane and the month behind it take no key, whatever has the keyboard; a test per place, with a red drill
- [x] #4 An open form with changes is never replaced without the Discard event question, whichever way the new one is opened; a test per way, with a red drill
- [x] #5 Every handler for a single key in desktop/qml is read for the same mistake (it acts under a condition and keeps the key otherwise)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The page's stops as the form's Tab chain, in from both sides. 2. What lies behind a page off. 3. The Discard question for every reuse of the form. 4. The other one-key handlers read.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1, #2: MeetingForm.tabChain() has Outlook's page too, pageStart and pageEnd take Tab in from outside, the handlers pass on what the chain doesn't use. tst_outlook_page_tab. In the description Tab still types a tab, as in Teams' own form, so Tab goes from the title to the description and Shift+Tab all the way round. Round and round as Teams' page goes: on an invitation there (Teams 26334, 2026-12-27) Tab after the Tracking pane's last button is on the page's first control, "Select an event charm", and Shift+Tab from that one is back in the pane. The stops Teams has and OST's page hasn't are TASK-0857.02's.
#3: CalendarView.covered turns the grid, the toolbar, the side pane and the month off while a page lies over them; sections() (F6) knows the web pages and the personal account's page too. tst_calendar_behind_a_page.
#4: guardRetained() asks for a form open in the calendar or in its own window too, not only for one left in Activity. Eight ways to open a form, each with changes and without: tst_calendar_open_over_changes. Five older tests (tst_calendar_late_people, tst_calendar_late_text, tst_new_meeting_options, tst_meeting_form_transaction_id, tst_meeting_form_list_values) and the app's test mode opened a form over changes, or shut it by its layer alone; they close it with closeForm() now.
#5: 694 handlers for one key. Four set accepted to true under a condition and leave the other case out: the form's Tab and Shift+Tab (this fault), its Esc (the other case is the open Discard question, which has the keyboard itself) and Up in the settings' search results (the other case moves the row). Nine more use Tab or Esc under a condition; each uses the key either way or drops it on purpose (Ctrl+Tab in the compose box). The other conditional ones are arrows, Enter and Space on a control where nothing around it waits for the key. No lint rule: nothing is left for it to find.
Tests on Qt 6.10 and 6.11; eleven red drills, each red in just the tests named beforehand. Offscreen in the whole calendar view, not in the running app (its test mode can't press keys).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
On Outlook's event page Tab and Shift+Tab go round the page's own stops and never to the calendar behind it. While a page lies over the calendar nothing behind it takes a key, and a form with changes is never reused without the Discard event question.
<!-- SECTION:FINAL_SUMMARY:END -->
