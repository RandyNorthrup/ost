---
id: TASK-0689
title: 'Search result rows as Teams: People rows, message card headers, relative dates'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T00:00:00Z'
updated_date: '2026-12-28T08:53:00Z'
labels:
  - parity
  - desktop
  - search
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams People tab rows: 'alias | email' with the query highlighted, presence badge on the photo, the guest (external) icon after guests' names and a third line for the office/department ('OST lab'). Messages cards: the chat's picture and name ('OST TEST 0611 picture | You and OST'; 'Meeting chat' for meeting chats). Files: 'Modified by OST Test 1 29 days ago' and '14 days ago'.
OST: People rows show only the email (no highlight, presence, guest icon or office line); message headers show the person's name with an initials circle; Files show '11/11/2026' where Teams says '29 days ago' and '15 days ago' where Teams says '14 days ago'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 People, Messages and Files result rows show Teams' lines, icons, presence and highlights
- [ ] #2 Relative dates use Teams' rules and rounding
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: branch parked/task-0689-search-rows (local in ~/coding/ost, 2026-12-11/12). Its own commits are ad6faa171, 75940214a and 9a5facfdc (147 lines; the four under them are TASK-0671's old work, superseded on main by 7fac5e30e). There: people hits carry Teams' alias, guest mark and office (src/api/search.rs, with a test), presence for everyone a results page shows (asked once per page), a meeting chat's and a named group chat's card header as Teams 26304, a hairline of at least one device pixel, and file times as Teams' formatDistanceStrict rounded down. Missing: a rebase onto today's SearchView.qml (rewritten by 7fac5e30e), the date rule's tests, and AC #3's side-by-side.

State check 2026-12-26 (shell, against origin/main babc5d5f7): nothing of this on main; the work waits on parked/task-0689-search-rows (local), so To Do stays and nothing is ticked. Missing: the rebase onto SearchView.qml (7fac5e30e), the date rule's tests, and #3's side-by-side.

Pull request branch task-0687-0689-search, 2026-12-27 (written with Gemini Neon from parked/task-0689-search-rows, reviewed against Teams 26334's own code and corrected with Claude).
- Ages (#2): not date-fns' formatDistanceStrict, as the parked branch had it, but Teams' own rule (its search module's sL): under a minute "a few seconds ago", whole minutes, whole hours, "Yesterday" from 24 to 48 hours, whole days up to 30, then "on November 5", with the year when it isn't this one. It writes "1 minutes ago" and "1 hours ago"; OST uses the same texts. A file the service names no activity of has the day in the list ("Modified by OST Test 1 on 11/5/2026") and the age in the grid. desktop/qml/file_age.mjs, desktop/tests/file_age.test.mjs.
- People (#1): the name with a guest's mark; title and department; alias (the first address up to its "@", not for a guest or another organization's member), address and phone with the terms marked; the office. Bars 1 px in NeutralStroke1, 10 either side. 79.6 tall with the address alone, 99.6 with an office (measured 2026-12-12); the title's line adds 19.6 by 26334's styles, not measured. Presence is asked for once per page.
- Messages (#1): the chat's picture (a meeting's calendar), its title only when it has one of its own, a bar, and who is in it; "Meeting chat" is Teams' text for a chat with nobody else in it, not its name for every meeting.
- Not taken over: Teams' label of the whole card, "People chat card is selected. Press Enter to open ... press Tab ...": OST's result cards can't be reached by keyboard, so it would be untrue. The person's name stays the card's name.
- The page's five hairlines were black on black in High contrast; they are white now.
Tests: desktop/tests/tst_search_row_lines.qml, people_carry_what_their_card_shows, file_lines_read_as_teams_words_them. Open, for a look beside Teams in Light, Dark and High contrast (#3): a person with a title and a phone, a guest, a room; a message from a named, an unnamed and a meeting chat; a file with and without activity, and one older than 30 days. #1 and #2 stay unticked until then.

Built so far (#1243): the result rows, message headers and ages described above. It replaces the branch parked/task-0689-search-rows named above. Open: #1 to #3 until a look beside Teams.
<!-- SECTION:NOTES:END -->
