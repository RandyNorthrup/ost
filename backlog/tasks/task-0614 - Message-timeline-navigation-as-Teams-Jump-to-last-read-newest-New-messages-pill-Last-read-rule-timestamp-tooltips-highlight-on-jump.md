---
id: TASK-0614
title: >-
  Message timeline navigation as Teams: Jump to last read / newest, New messages
  pill, Last read rule, timestamp tooltips, highlight on jump
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T11:51:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §1, §4, §5):
- Floating buttons: "Jump to last read" while the divider is off-screen, "Jump to newest", a "New messages" pill with a count, "Recent".
- "Last read" shows whenever the horizon is non-zero: above the oldest newer message from someone else (own when bookmarked), role=heading, including above the oldest loaded message.
- Timestamp tooltip / aria: "Today at 10:32 AM", "Yesterday at …", "November 6, 2025 10:32 AM".
- A deep-linked or jumped-to message (quote click, pinned banner, search) is highlighted for 4 s.
- Synthetic rows: the retention notice and "You won't see messages that were sent before you joined the chat."

Gap items: docs/parity/gaps-chat-messages.md §C1 (2), §C3 (4).

Built so far: jumpToMessage (Conversation.qml:1102-1106) used by quotes, the pinned banner and Find; Ctrl+J jumps to newest; the Last read line (Conversation.qml:1376-1386); day dividers and Teams' relative stamps (TASK-0450/0451).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jump to last read, Jump to newest and the New messages pill appear and act as Teams'
- [x] #2 Last read follows Teams' rule including above the oldest loaded message, as a heading
- [x] #3 Message times have Teams' tooltip and accessible text
- [x] #4 A jumped-to message is highlighted for 4 s
- [x] #5 The retention and joined-later rows show where Teams shows them
- [x] #6 Compared side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's message pane (74041, 210311) and check it live in Teams on the web and Teams desktop
2. Timeline rules in timeline_nav.mjs with node tests; JumpButton.qml
3. Highlight on jump, time tooltips and aria, Last read heading, retention notice
4. Check OST live with the harness against Teams desktop; correct the spec
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (2026-12-09): Teams 26304's message pane (74041 `Ya`, 210311) read from its bundles; live in Teams on the web as OST Test 3 (headless Chrome on linuxlt, then testpc1 WSL) and Teams desktop on testpc1 (ost-test1, UIA + screenshots).
- Live flags: enableJumpToNewestMessageButton off (scrolling up in a read chat shows nothing), enableJumpToLastReadMessageButton on (Jump to last read with "take me to: Newest message"), deeplinkMessageHighlightDuration 4.
- Desktop shortcut Ctrl+J (aria-keyshortcuts Control+J on testpc1); web Alt+J.
- Built: timeline_nav.mjs (+ node tests), JumpButton.qml, highlight ring, showMessage deep links (quotes, pinned banner, forwards, Find, Jump to last read), Theme.messageStampLong time tooltips / aria, Last read heading above the oldest loaded message and above the date divider, 28 px item, landing centred, first unread skips calls/control rows and 0 horizons, retention notice from retentionHorizonV2.
- OST checked live (harness --tl-commands, test3, linuxlt): landing centred with Jump to newest; gone at the newest and not back; Jump to last read at the top with "Newest message", clicked → centred + ring; New messages for OST Test 2's message while reading above, gone on click; Ctrl+J toggles. testpc1 WSL: buttons 32 in at a 652 px pane.
- Desktop vs OST: Jump to newest 128 x 26 at Teams desktop zoom 0.9 (= 142 x 28) vs OST 142.9 x 28; right inset 66/0.9 = 73 vs 74.
- Not verifiable live: retention notice (no retention policy on the tenant's chats); partial_history only in chat reply chains (threading in chats), which OST doesn't have.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
### Cause
OST had only Ctrl+J (newest), no floating jump buttons, no highlight on a jumped-to message, no tooltip or screen reader text on message times, hid the "Last read" line above the oldest loaded message, drew it as a separator under the date divider, and had no retention notice.

### Fix (Teams 26304's message pane 74041 `Ya`, read from its code and checked live)
- `desktop/qml/timeline_nav.mjs` (node tests in `desktop/tests/timeline_nav.test.mjs`): Teams' rules for **Jump to newest** (after landing on the last read message, until the newest is on show, once a visit), **Jump to last read** (with "take me to: Newest message", in a chat that opened unread, while the line is off screen), **New messages** (others' messages arriving away from the newest, never with Jump to newest, no count) and **Ctrl+J** (UnreadThreadNavigation: between the last read message and the newest).
- `JumpButton.qml`: Teams' small primary button (28 tall, radius 4, NeutralStrokeAlpha2 edge, 20 px arrow, 14 semibold), light, dark and High contrast, tooltip with the shortcut, keyboard and screen reader names; placed 74 / 32 / 20 in (30 compact), 16 under the top or 32 over the compose box; made only while one shows (nothing added to an idle conversation).
- Deep-link highlight: quotes, the pinned banner, a forward's original, Find in chat and Jump to last read centre the message and draw Teams' inset DarkOrange ring fading over 4 s (older pages load until the message is there).
- Message times: tooltip and accessible text "Today at 3:04 PM", "Yesterday at …", "Friday, December 4, 2026 11:25 PM" (`Theme.messageStampLong`); grouped messages carry it for screen readers.
- "Last read": shown above the oldest loaded message too, a heading, Teams' 28 px item (rules 20 down, one device pixel, 20.5 from the text), above the date divider, centred when an open lands on it; the first unread skips calls and control messages, and a 0 horizon gives no line.
- Retention notice: `threadProperties.retentionHorizonV2` (chat list → `retention`), "We've deleted older messages due to your org's retention policy. Learn more" at the top once all pages are in.
- Spec corrected (`docs/spec/messages-and-composer.md` §1, §4, §5).

### Live checks
- Teams on the web (OST Test 3, headless Chrome on linuxlt) and Teams desktop (testpc1, ost-test1): the buttons' states, text, styles, positions and tooltips; Ctrl+J on desktop (aria-keyshortcuts Control+J); the highlight's keyframes; the Last read geometry and its order above "Today"; the time tooltips.
- OST (harness `--tl-commands`, profile test3, linuxlt): landing centred on Last read with Jump to newest; Jump to newest gone after reaching the newest and not back; Jump to last read at the top with "take me to: Newest message", clicked: centred and ringed; New messages appearing for a message from OST Test 2 while reading above, gone on click; Ctrl+J between last read and newest.

### Not verified live
- The retention notice: the test tenant has no retention policy on chats (built from Teams' code).
- "You won't see messages that were sent before you joined the chat." appears only in a chat's reply chain (threading in chats), which OST doesn't have.
<!-- SECTION:FINAL_SUMMARY:END -->
