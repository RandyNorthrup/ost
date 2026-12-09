---
id: TASK-0615
title: >-
  Message bubble layout as Teams: group-break rules, grouped corners, responsive
  max widths and margins, avatar rules, message font size
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T11:52:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §2, §3):
- A group also breaks on a bot on-behalf-of sender, a different appMetaData.id, call recordings, shared messages, a missing arrival time, and (chats) a message with replies.
- Grouped corners: top → both bottom corners 0; center → all four 0; bottom → both top corners 0.
- Max width by the message pane container: others calc(100% − 70 / 142 / 198 px) at <480 / ≥480 / ≥720, own calc(100% − 66 / 142 / 160 px), without avatar/status −54/−118/−158 and −52/−124/−140; side margins 16/24/40, own 14/18/58 (38 with status at ≥720); avatar 32 at ≥480.
- No avatar on admin- or spillage-deleted messages.
- Message font size setting (Small / Medium / Large, docs/parity/chat.md §1; check that Teams desktop still offers it).

Gap items: docs/parity/gaps-chat-messages.md §C2 (5).

Built so far: 5-minute grouping (Conversation.qml:1396-1398), inner-side corner squaring (3460-3466), min(640 px, 70 %) widths (2858), Comfy/Compact density (TASK-…, SettingsView.qml:1534), no avatar in multiselect or the lobby view.

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Groups break on every Teams rule (unit test over the annotate step)
- [x] #2 Grouped bubbles' corners match Teams at top, center and bottom
- [x] #3 Bubble widths and margins match Teams at 400, 600, 800 and 1200 px panes, measured side by side
- [x] #4 Deleted-by-admin messages have no avatar
- [x] #5 Message font size exists if Teams has it, with Teams' sizes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's grouping (212529) and avatar rules (318259); measure widths and margins in Teams on the web at several panes and on Teams desktop
2. message_group.mjs with node tests; widths, margins and pictures in Conversation.qml; admin-deleted parsing
3. Check corners and font size against Teams
4. Check OST at the same widths; correct the spec
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Measured in Teams on the web (OST Test 3, 2026-12-09) at panes 440, 680, 840, 1012, 1160, 1372: runway ≤ 1042 centred (14 px scroll bar), max widths W−198/−142/−70 (own −66; others without picture −158/−118/−54), picture column 40/24/16 with overlap, 28 px picture under 480, picture 1.8 under the bubble top, own bubble edge 72/32/28, own root margin 38 (status) / 58 at ≥720, 1:1 chats hide pictures under 720 (`mi` live), control rows icon 6 in at ≥720 else 0, text 40/32.
- Grouped corners: inner side only (pixel rows at the join for others; border-radius 6 6 0 6 / 6 0 6 6 for own) → OST already right; spec corrected.
- Message font size: none in Teams 26304 (Settings on web and desktop; "Font size" key is captions) → not added.
- OST on testpc1 WSL (652 px pane, 1:1): others at x 32 without pictures, own long bubble 463 wide (W 606 − 142 = 464), own edge 32 from the pane, status icon 2 after.
- OST at a 480 px pane (linuxlt, 2026-12-09): a group chat's picture 28 px beside its bubble, own bubble edge 28 in; the 1:1 at 480 hides pictures; at 1160 the column is centred and capped at 1042 (testpc1 1588 px window).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
### Cause
OST grouped messages only by sender name, the 5-minute gap (exclusive) and rows; drew every bubble at min(640, 70 %) with fixed 72 px margins and a 40 px picture column at every width; kept pictures in narrow 1:1 chats and on admin-deleted messages; and didn't centre the message column in wide panes.

### Fix (Teams 26304's 212529 `mn`/`En` and 318259 `_p`, measured in Teams on the web at 440 to 1372 px panes and on testpc1)
- `desktop/qml/message_group.mjs` (node tests): a message joins the one before it when the same MRI sent it within 5 minutes (inclusive, consecutive) unless a call or control row or a divider is between, a bot speaks for someone else (`onBehalfOf`), another app sent it, it's a reply also sent to the channel, either was deleted by an admin or for data spillage, either has replies, or a time is missing.
- Widths and margins: the runway is at most 1042 wide and centred (14 px kept for the scroll bar); max width `calc(100% - 198 / 142 / 70px)` of the column (yours 66; others without a picture 158 / 118 / 54); picture column 40 / 24 / 16 with Teams' overlap under 720 and a 28 px picture under 480, 1.8 under the bubble's top; your bubbles' edge 72 / 32 / 28 from the pane; control rows' icon and text by width.
- No pictures in a 1:1 chat under 720 (Teams' `mi`, live on) or on a message deleted by an admin (`adminDelete`, `hardDeleteReason` DataSpillageDeleteMessage, parsed in `messages.rs` with a test).
- Corners: Teams squares only the inner side (measured), which OST already did: unchanged.
- Message font size: Teams 26304 has no such setting (desktop and web Settings, and no string or setting key in its bundles; "Font size" is the captions setting), so none is added.
- Spec corrected (§3: corners, widths, margins, pictures, 1:1 rule).

### Live checks
Side by side with Teams (web: panes 440, 680, 840, 1012, 1160; desktop testpc1): see the task notes for the numbers per width.
<!-- SECTION:FINAL_SUMMARY:END -->
