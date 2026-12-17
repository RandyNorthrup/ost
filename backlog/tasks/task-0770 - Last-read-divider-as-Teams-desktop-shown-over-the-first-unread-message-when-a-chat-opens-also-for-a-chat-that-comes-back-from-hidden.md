---
id: TASK-0770
title: >-
  Last read divider as Teams desktop: shown over the first unread message when a
  chat opens, also for a chat that comes back from hidden
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-13T16:12:00Z'
updated_date: '2026-12-15T13:57:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen while checking TASK-0706 (2026-12-12, testpc2, Teams desktop 26334, OST as test2). OST Test 3 sent a message into a chat that test2 had just hidden, so the chat came back with one unread message. Opening it:
- Teams draws its "Last read" divider over the unread message: a brand rule across the list with "Last read" centred in brand text.
- OST draws none.

TASK-0614 built OST's Last read rule, so this case escapes it: either OST marks the chat read before the rows are made, or the first_unread rule misses a chat that was hidden. To do:
- Measure Teams' divider: its text, rule, colours and spacing, in Light, Dark and High contrast.
- Read the rule for when it shows and when it clears from Teams' bundles.
- Make OST match for this case and the ordinary unread case.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' rule for when the Last read divider shows and clears is read from its bundles and documented in docs/spec
- [ ] #2 OST shows the divider where Teams does (ordinary unread chat, and a hidden chat that a new message brings back), with Teams' text, rule, colours and spacing
- [ ] #3 Compared side by side with Teams desktop on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-13/14 (Teams desktop 26334, testpc2): the rule and the divider's look are read from the bundles and written into docs/spec/messages-and-composer.md ("Last read", Teams desktop 26334). Live on 2026-12-14 at 08:08-08:10 UTC, OST main 84a114fc9 as test2 and test3 sending:
  - B: OST perf chat 18, Teams opened first: Teams showed the line; OST, opened after Teams had read the chat, showed none.
  - C: the same chat, OST opened first: OST showed the line at y 666, its text at 988 (51.92 wide), lines 558-967.5 and 1060.4-1470; Teams too, at y 666, text 988.52 (50.97 wide), after OST had read it.
  - A: OST Test 3, Teams having opened it earlier in its session: Teams showed the line.
- So the look and placement match. The difference left is whose horizon: Teams keeps its own until it opens the chat again, so another device reading the chat doesn't take its line; OST asks the server at open (read_at_open). To do: open with the read position this run last knew for the chat when another device has advanced the server's since.
- The 2026-12-12 hidden-chat case and the 2026-12-13 tries without a line were the same effect: OST or a stale Teams had read the chat first (Teams' push had stalled until a restart).

Built so far (#609): a chat opens with the earlier of the server's read position and the one this run knew (messages::remember_read_position from the chat list's loads and our own reads, keeping the later; bookmark_read_position for your own Mark as unread; opening_read_position in load_messages' read_at_open), as Teams keeps its horizon until it opens a chat (278429 y -> 982756 _). Tests: a_chat_opens_with_the_read_position_this_run_knew_if_earlier, mark_unread_moves_the_known_read_position_back_to_its_bookmark. Still to do: the live re-check on testpc2 (Teams opens the chat first, then OST; both show the line), booked 2026-12-15 13:30 UTC, and AC #2/#3's hidden-chat case and themes.

- #609 live, 2026-12-15 13:32-13:36 UTC (testpc2, Teams desktop 26304.1215.5447.8183, OST main + #354 + #609 + #610 + #617, both as test2): Teams had visited the 1:1 with OST Test 3 earlier in its run; test3 sent three messages; Teams opened the chat first (13:32:58) and showed "Last read" above "message 1 of 3". OST opened it after Teams had read it (13:35:40, after a 180 s HTTP 429 hold on test2's chat service) and showed its line above the same message, as Teams (the opening read position: the earlier of the server's and the one this run knew). Still open: the hidden-chat case (AC #2) and Dark/High contrast (AC #3).
<!-- SECTION:NOTES:END -->
