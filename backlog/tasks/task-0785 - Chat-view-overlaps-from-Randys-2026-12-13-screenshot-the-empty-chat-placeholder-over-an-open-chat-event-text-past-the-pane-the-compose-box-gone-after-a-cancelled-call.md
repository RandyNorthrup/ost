---
id: TASK-0785
title: >-
  Chat view overlaps from Randys 2026-12-13 screenshot: the empty-chat
  placeholder over an open chat, event text past the pane, the compose box gone
  after a cancelled call
status: To Do
assignee: []
created_date: '2026-12-13T20:41:00Z'
labels:
  - parity
  - desktop
  - chat
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy saw OST draw parts of the chat view over each other (linuxlt, 2026-12-13 12:38 PT, the TASK-0492 agent build of main ac981c10). From his screenshot, in a chat whose messages were on show:
1. "Select a chat to start messaging", the empty view text, is drawn over the message list (over "OST Test 1 started recording.").
2. A recording-saved event row ("Recording has been saved to OST Test 1s OneDrive and will expire in 119 days. Remove expiration") runs past the panes right edge instead of wrapping.
3. The compose box is missing and the header with it; at the bottom a red status bar says "Call cancelled".
4. The hover reaction bar over the last bubble: its place is to be checked against Teams.

Causes found in the code: (1) and (3) the conversation treats an open chat whose name is empty as no chat (the header, the compose box and the placeholder go by chatName, the message list doesnt); a chat opened without its name (a toast, a call, a link) shows its messages under the placeholder, with no header or compose box. (2) the event rows text is as wide as the row less its margins, not less the time in front of it. (3) also: hanging up an outgoing call while it rings shows the cancellation as an error in the status bar (Teams shows none).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The empty view text shows only when no chat is open, never over a chat; a chat opened without its name takes its name from the chat list, with its header and compose box
- [ ] #2 Event rows (calls, recordings, members...) wrap within the pane at every width, their text beside the time as Teams
- [ ] #3 Hanging up a ringing outgoing call shows no error; the chat keeps its compose box
- [ ] #4 The hover reaction bar over a bubble is where Teams desktop puts it (checked live)
- [ ] #5 An automated overlap check (text over text, text past its pane, text covered) runs over the chat view and fails on the old code for (1) and (2)
<!-- AC:END -->
