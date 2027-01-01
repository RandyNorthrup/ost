---
id: TASK-1358
title: >-
  Calendar: a dialog, an upload and a save stay with the meeting they were
  started in
status: In Progress
assignee:
  - '@finisher-agent'
created_date: '2026-12-28T10:32:00Z'
updated_date: '2026-12-31T10:23:00Z'
labels:
  - calendar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The calendar's form shows one meeting's page after another. A dialog left open over meeting A (Cancel meeting, Forward, an answer with a note, RSVP, who gets the update, Edit series, Meeting options, Discard, a file dialog) acted on whichever meeting the form showed when it was answered. A late answer (an uploaded file's link, an attachment, a finished or failed save) went to that page too. So another meeting could be cancelled, forwarded, changed or closed. Fixed since 0.6.13; what's left is a look with two test accounts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A dialog opened over a meeting closes when the form goes on to another meeting or a new one, and acts on no other meeting than its own
- [x] #2 An uploaded or attached file, and a save that ends late, count only for the page they were started in; a file for a page that is gone is told by name
- [x] #3 A personal account's event page does the same
- [x] #4 Tests for each way, each with a red drill
- [ ] #5 Live with two test accounts: a file attached to one meeting while another one opens in the form ends up in its own meeting only
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Each page the form shows has a number, a new one each time one opens or closes; turning the page closes what is open over it.
2. A dialog keeps the number of the page it was opened over and does nothing for another.
3. What a page asks for carries its number, and only that page takes the answer; a file for a page that is gone is told by name.
4. The same for a personal account's event page.
5. A test for each way, each with its fault put in; a live look with two test accounts.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Fixed in 0.6.13 first; this is the same fix on main, joined with TASK-1347 (the page behind takes no key) and TASK-1344.
- #1 to #3, by tests: desktop/tests/tst_a_dialog_answers_for_its_meeting.qml (55: twelve dialogs, each over another meeting, over a page that comes late and over a new meeting from a link, and its own meeting still) and desktop/tests/tst_a_page_takes_its_own_answers.qml (56: every answer a page waits for, after another page, after it closed and after it was opened again, both kinds of save, the file dialogs, the personal account's page); desktop/tests/calendar_place.test.mjs (6).
- #4: 16 faults put in one at a time, 144 tests predicted red: exactly those went red.
- The whole on main 1f160b7ea6: 28 Dec, on Ubuntu 26.04: 1846 desktop, 156 ost-vfx and 5254 engine tests passed, clippy with and without the desktop's test feature, the format check, and all 340 QML test files on Qt 6.10.2.
- Meeting options' answers name their meeting already, so any page of that meeting takes them.
- #5 is open: it needs two accounts and Teams beside OST. The smaller things found beside it are filed as a task of their own.
- After the rebase on main f0ea74aef3, which has the form's dialogs by keyboard (TASK-0857.03): 20 QML test files of the calendar and its form (359 tests) on Qt 6.11.2 and all 906 Node tests passed.
<!-- SECTION:NOTES:END -->
