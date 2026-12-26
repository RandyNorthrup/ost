---
id: TASK-1109
title: Accessible names without HTML, and no focus stop without a name
status: In Progress
assignee:
  - '@claude-callbar'
created_date: '2026-12-24T16:08:00Z'
updated_date: '2026-12-25T19:38:00Z'
labels:
  - a11y
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the TASK-1097 keyboard walk (2026-12-24, linuxlt, ost-test4, harness --tab-walk-probe). A system-message row that takes focus reports its rich text as its accessible name, tags and all (<a href="ost:person:0" style="text-decoration: none; color: #616161">OST Test 2</a> removed ...), so a screen reader reads the markup out. The conversation header's Avatar (an F6 stop) and the calendar's Flickable (where F6 lands) have an empty name, and Search, More list options and that Avatar report role 0. Teams names every stop with plain text and gives each a role.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No focusable item's accessible name contains markup: a message row's name is its plain text (people's names, not tags)
- [ ] #2 Every item that can take focus by Tab or F6 has a non-empty accessible name and a role other than none
- [ ] #3 A test walks Tab and F6 through a signed-in window with a system message, the conversation header and the calendar, and fails on a name with markup, an empty name or role 0 at any stop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): the fix is on main (42db3569d) with tests for the stops the walk named (tst_accessible_names.qml: test_a_system_row_reads_its_words_not_its_markup, the header picture, the chat list's buttons, the title bar's search, the calendar's side pane; accessible_names.test.mjs's source check), red on main per the commit (no run id). All three stay open: #1 and #2 say every focusable item and every Tab/F6 stop, which only the walk of #3 shows; #3 not built (each test makes one component; no Tab/F6 walk through a signed-in window, and --tab-walk-probe isn't in the repo). Until it is: the TASK-1097 walk again on linuxlt as ost-test4, in a chat with a system message, about 20 min.

Task check 2026-12-25: status was To Do, but the fix is on main (42db3569d). So In Progress. #3's walk is booked: cb1226 leg F, the tab walk on linuxlt, 2026-12-26 01:30-04:10 UTC.
<!-- SECTION:NOTES:END -->
