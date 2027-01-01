---
id: TASK-0945
title: >-
  Search: the title bar's search box keeps the query on the results page, as
  Teams (found in TASK-0671)
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-22T00:11:00Z'
updated_date: '2027-01-01T03:48:00Z'
labels:
  - search
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0671's side by side on 2026-12-21 (Teams desktop 26334 on testpc1, ost-test1, 984 x 780; testinfra/search671/out2/*/teams-all.png).

On the search results page, Teams keeps the query in the title bar's search box: "ost" with its clear (x) button, in Light, Dark and High contrast. OST shows the box empty, with its "Search (Ctrl+E)" placeholder.

Measured on 2026-12-22 at 03:52 UTC (Teams desktop 26334, testpc1, ost-test1; testinfra/search671/teams_search_query.mjs, out4/teams-query.jsonl):
- On the results page the box holds "ost" (not focused) and the results show.
- After leaving for Chat (app bar), the box is empty and the results page is gone.
- After the title bar's Back, the results page comes back, but the box stays empty.
- Clearing the box and going to Chat leaves Chat selected with its list showing.

So Teams keeps the query in the box only while the results page is the one it opened from a search; leaving clears it, and Back does not refill it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 On the results page, OST's title-bar search box shows the query and its clear button, as Teams does, in Light, Dark and High contrast
- [x] #2 As Teams: leaving the results page clears the box, and coming back with Back shows the results with the box still empty
- [x] #3 Clearing the box (its button or by hand) behaves as Teams' does
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Slot s0945a, testpc2, 2026-12-23 20:30–20:43 UTC (OST Test 2; Teams 26334 read over CDP first; OST = this branch's harness build at Teams' window size 1600x852):
- On the results page the box keeps the query ("ost") in Light, Dark and High contrast; going to Chat empties it, in all three. Not read: the clear button's presence, and the box after Back to the results (AC #2's second half). The harness's shot timer quit OST about 30 s after sign-in, before the mode's Back step (the runner passed a screenshot path; same trap as TASK-0632's 18:35 run), so each theme's step ended red at "chat".
- Pictures of each state in each theme are kept with the slot's output. 0 QML errors. OST stopped, its tokens and folders removed, testpc2 muted.

Backlog collection 2026-12-25 (status checked against origin/main 5a02ebc4d): In Progress, not To Do: the box's behaviour is on main (74280254b). Slot s0945a (2026-12-23) read the kept query in Light, Dark and High contrast and the box emptied on leaving; not read yet: the clear button, the box after Back (AC #2's second half), and clearing (AC #3). No criterion is ticked until those are read.

Built so far on task-0945-search-box (2026-12-27; written with Gemini Neon, reviewed and reduced):
- Leaving the results page empties the box with the keyboard in it too (before, Ctrl+E on the page and then Chat left the words there). Main.qml: the results page's onShownChanged; TitleBar.qml: leaveResults.
- High contrast: the clear button's glyph turns black on the light hover fill. Below 720 px Ctrl+E unfolds the box, and words in it keep it unfolded.
- Tests: tst_title_bar_search_box.qml (the query and its clear button in Light, Dark and High contrast; leaving with the keyboard in the box and elsewhere; Back; clearing by button, by hand and with Escape; a narrow window) and search_box_results.test.mjs (Main.qml's two handlers). A cloud run at 3d05a5f2f in CI's image: all 171 QML test files, 824 Node tests and ost-desktop's 1196 Rust tests pass, qmllint is at its baseline. On main's old files 7 of the 11 QML cases and 2 of the 3 Node tests fail; each of seven drills turned its own tests red.

Still open for the ticks: one look at the running app, about 5 minutes on a test PC, signed in: --search-box-test now logs `clear` (the clear button shows) next to the box's text, at the results, in Chat and after Back, in each theme. Clearing (#3) is proven by the tests alone.
Built so far (#1121): the box empties on leaving the results page with the keyboard in it too, its clear button is seen in High contrast, and below 720 px Ctrl+E unfolds it; tests for all three criteria. Open: one look at the running app for the ticks (--search-box-test, about 5 minutes on a test PC).

Measured 2027-01-01 03:16-03:18 UTC with the real program against ost-mock-services (commit 7f7fc5f3db, main f3593b13b1's files for the box; headless sway, 1600 x 900, real keys and clicks), in Light, Dark and High contrast, all the same:
- #1: on the results page of "budget" the box holds the query and its clear button shows. Teams' side is s0945a's (2026-12-23, Teams 26334: the query stays in the box in all three themes).
- #2: in Chat the box is empty and has no clear button; after Back (Alt+Left) the results show again and the box is still empty.
- #3: emptied by its button, the box keeps the keyboard and the results stay; emptied by hand (Backspace) the same; Escape empties it and gives the keyboard back. Each time the clear button goes with the words.
Pictures of the title bar at each step were looked at: nothing cut off; in High contrast the button's hover fill is light blue with a black glyph.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The title bar's search box keeps the query and its clear button on the results page, is empty after leaving it and after Back, and is cleared by its button, by hand and with Escape, in Light, Dark and High contrast. Built in #1121 with tests for all three criteria; measured 2027-01-01 with the real program against the mock services.
<!-- SECTION:FINAL_SUMMARY:END -->
