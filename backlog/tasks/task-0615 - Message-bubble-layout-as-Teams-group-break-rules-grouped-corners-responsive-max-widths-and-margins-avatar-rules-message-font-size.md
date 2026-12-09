---
id: TASK-0615
title: >-
  Message bubble layout as Teams: group-break rules, grouped corners, responsive
  max widths and margins, avatar rules, message font size
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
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
- [ ] #1 Groups break on every Teams rule (unit test over the annotate step)
- [ ] #2 Grouped bubbles' corners match Teams at top, center and bottom
- [ ] #3 Bubble widths and margins match Teams at 400, 600, 800 and 1200 px panes, measured side by side
- [ ] #4 Deleted-by-admin messages have no avatar
- [ ] #5 Message font size exists if Teams has it, with Teams' sizes
<!-- AC:END -->
