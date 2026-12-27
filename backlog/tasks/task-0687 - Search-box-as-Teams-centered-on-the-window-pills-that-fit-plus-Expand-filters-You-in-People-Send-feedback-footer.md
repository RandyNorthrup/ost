---
id: TASK-0687
title: >-
  Search box as Teams: centered on the window, pills that fit plus Expand
  filters, You in People, Send feedback footer
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-12T00:00:00Z'
updated_date: '2026-12-28T08:53:00Z'
labels:
  - parity
  - desktop
  - search
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams: the box is 417 x 32 at x 307.5 at rest and 468 wide at x 256.5 while focused or holding a query, centred on the window (centre 490 at 984). The empty-focus popup (468 wide) shows the scope pills that fit (Messages, Files, Channels, Group chats, Meetings) and an 'Expand filters' chevron (28 px at its end); People includes you ('OST Test 1 (You)'); the footer is 'Send feedback' (12 px #616161) with thumbs up/down. Typed: from:<person>, Messages, Files, Channels pills that fit, then the chevron.
OST: the box is 468 wide at x 138 (centre 372), all six pills with no chevron, People without you, and a 'Tip: Go right to a chat or channel (Ctrl+G)' footer.
Note: the title bar itself is TASK-0632's; coordinate the box position with that task's owner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The search box is positioned and sized as Teams at rest, focused and with a query
- [ ] #2 The suggestion pills show the ones that fit and an Expand filters chevron that shows the rest, as Teams
- [ ] #3 People in the empty-focus popup include you as Teams; the footer is Teams' Send feedback with the thumbs
- [ ] #4 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Slot s0945a, testpc2, 2026-12-23 20:30–20:43 UTC (Teams 26334 and OST at 1600x852, OST Test 2):
- Teams: the box's input at rest x 517.5, w 613, h 32 (its search icon sits in the 51 px before it, so the box spans 466.5–1130.5); typed in, the input narrows to 581 (the clear button). The popup focused and typed in: x 466.5, w 664, h 576.3 (empty focus) and 596.4 ("ost"), footer "Send feedback" with the thumbs.
- OST: the box x 466.5, w 664, h 32 at rest, focused and typed in (the same span as Teams'); its popup w 664, h 592.2 (empty focus) and 596 ("ost"). Empty focus pills: Messages, Files, Channels, Group chats, Meetings, Images (all whole); with "ost": from:OST Test 3 first, then the same six.
- Side by side, the box's edges, icon and placeholder start line up; Teams' placeholder at rest was a tip ("Press Ctrl+G to go right to a chat or channel"), OST's "Search (Ctrl+E)".
- Not settled by this run: Teams' empty-focus pills and Expand filters chevron (the reader picked up the feedback thumbs, not pills), so AC #2 and the 16 px difference in the empty-focus popup's height need another reading.

Built so far: branch parked/task-0687-search-box (local in ~/coding/ost, 8 wip commits of 2026-12-11/12 on a main of 12-11; 134 lines in SearchSuggest.qml, TitleBar.qml, src/api/autosuggest.rs, backend_chat.rs). There: the pills fold to the ones that fit with an Expand/Collapse filters chevron (AC #2), and People with nothing typed taken from the zero-query powerbar reply's People group in the service's order, you included (AC #4). Superseded on main since: the box's place and width (main's TitleBar.qml model measured on winpc) and the Tip row (on main). Missing: a rebase onto today's SearchSuggest/TitleBar (74280254b changed the title bar's box), tests, and AC #1/#3's side-by-side in Light, Dark and High contrast.

State check 2026-12-26 (shell, against origin/main babc5d5f7): #1 ticked: slot s0945a (2026-12-23 20:30–20:43 UTC, testpc2, 1600x852, above) read OST's box at x 466.5, w 664, h 32 at rest, focused and typed in, the span of Teams 26334's box with its icon (466.5–1130.5, h 32); main's TitleBar.qml model gives it. In Progress: that part is on main, the rest waits on parked/task-0687-search-box (local). Missing: #2 and #3 (pills and Expand filters, People with you, the Send feedback footer) after the rebase, their tests, and #4's side-by-side in Light, Dark and High contrast.

Pull request branch task-0687-0689-search, 2026-12-27 (written with Gemini Neon from parked/task-0687-search-box, reviewed and corrected with Claude). #2: the pills that fit, then a 28 px chevron 36 from the band's end, "Expand filters" / "Collapse filters" (Teams' own texts, autosuggest_reflow_expand_filters and _collapse_filters in 26334; its button says aria-expanded, here "Expanded" / "Collapsed" as the description). Folded pills are out of reach of the keyboard and the screen reader. Tab goes box, pills, chevron, thumbs; the arrow keys move within the pills; Escape returns to the box. The pills no longer scroll sideways. #3: People with nothing typed is the reply's own People group in its order, you as "(You)"; the top-N people stand in when there is none. The Send feedback footer was on main. Tests: desktop/tests/tst_search_suggest_pills.qml, zero_query_people_are_the_replys_people_group_you_among_them. Open, for a look beside Teams in Light, Dark and High contrast (#4): the pills' 25 px height and 11 px padding and the chevron's place (measured on testpc1 2026-12-12 in 26304 only), how many pills show at 468 and at 664, and the empty popup's height (16 px more than Teams' on 2026-12-23). #2 and #3 stay unticked until then.

Built so far (#1243): the pills that fit with Expand filters, and People as the service names them. It replaces the branch parked/task-0687-search-box named above. Open: #2 to #4 until a look beside Teams.
<!-- SECTION:NOTES:END -->
