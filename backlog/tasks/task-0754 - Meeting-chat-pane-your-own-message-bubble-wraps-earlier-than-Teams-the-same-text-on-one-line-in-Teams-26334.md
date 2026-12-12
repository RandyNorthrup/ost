---
id: TASK-0754
title: >-
  Meeting chat pane: your own message bubble wraps earlier than Teams' (the same
  text on one line in Teams 26334)
status: In Progress
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T07:58:00Z'
updated_date: '2026-12-12T10:44:00Z'
labels:
  - calls
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the meeting chat pane at 1008x712, Teams 26334 (testpc2, ost-test2, 2026-12-12 07:49 UTC, CDP) shows your own message "OST spacing check (test accounts only)" on one line in a bubble 263 wide (x 717..980, the chat-pane-message 36 tall). OST (the same text sent from its pane, ost-test3, integration harness build) draws the bubble at the same width but wraps the text onto two lines ("... (test accounts" / "only)"), so the bubble is taller. The bubble's text padding or font metrics differ. Screenshots: meetx scratch shots/s9-teams-msg.png and s9-ost-msg.png.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Your own message's bubble in the meeting chat pane has Teams' width, padding and line breaks at the same pane size (checked with that text and a longer one)
- [ ] #2 Others' messages in the pane are checked the same way
- [ ] #3 Side-by-side measurements in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 on testpc2 (ost-test2 as organizer in "OST organizer card check", meeting chat pane, 1008x712, CDP, 2026-12-12 10:40 UTC). Own message bubble (chat-pane-message):
- 263.25 x 36 at x 716.75.
- padding 6px 11px 8px inside a 1 px transparent border, so the text is 12 in on each side, 7 down, 9 above the bottom.
- max-width calc(100% - 66px) of the 331 px column (265); radius 6; #E8EBFA; 14px/400/20px.
- The text "OST spacing check (test accounts only)" is 239.25 wide, on one line.
- The time "2:40 AM" (12/400 #616161) is 12 under the item's top, right-aligned to the bubble at 980; the bubble starts 2 under it.

OST before (main): bubble padding 16 (the main chat's), so the same text had 265 - 32 = 233 px and wrapped onto two lines (shots/s9-ost-msg.png). The body already sits 7 down.

OST now: in a meeting chat pane (pane && meeting chat) the bubble's horizontal padding is 12; the main chat keeps 16.
- Others' messages (AC #2) weren't observable: the session had one account in the meeting. To check.
<!-- SECTION:NOTES:END -->
