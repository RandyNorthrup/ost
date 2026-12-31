---
id: TASK-1099
title: Opening a chat asks the server once, as Teams
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-24T12:52:00Z'
updated_date: '2026-12-31T10:31:00Z'
labels:
  - performance
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured live on testpc2 on 2026-12-24 (TASK-0917 #4): OST makes about 4.4 requests to open a chat it kept and 6.6 for the first open after a start, where Teams desktop makes about 1 (read horizons). What is left on OST's side per open: the header's thread read, the suggestions' conversation read and the drafts read; a cold open adds the delta and rcmetadata. Repeated reads also bring OST to the chat service's request limit sooner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Opening a chat OST kept makes at most 1 request to the chat service
- [ ] #2 The first open after a start makes at most 2
- [ ] #3 The header's thread is kept and refreshed by the push that changes it (a rename, members added or removed), not read on each open
- [ ] #4 The suggestions' conversation read happens only when suggestions are shown, from the messages already there
- [ ] #5 Drafts come from the store the pushes keep up to date, not a read on each open
- [ ] #6 A cold open reads the delta and rcmetadata together where the service offers it, otherwise after the first picture is on screen
- [ ] #7 The six staleness legs of TASK-0917 #2 still show the change (message, reaction, member added and removed, renamed and back)
- [ ] #8 Counted live against Teams desktop with chats chosen by id that Teams lists for the other account, and their titles looked up on that side
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28, counted live (#1240 at 345b57c63, TASK-0917's note of that day): a warm open 2 requests, the read horizons and the write of where you have read to; the first open of a chat after a start 6, of which the thread's goes with the chat list read once more after the start's report of lost pushes (#1240). #2 (at most 2 for the first open) isn't met: the delta, the conversation and the saved marks remain, the last two once the messages are on screen while the chat list is current.

2026-12-31 (#1240): the thread is still read once for each open of a group chat, for its tabs, meeting and picture (TASK-0935's note of that day). #1 and #3 stay open with #2 and #8 until the live look says which of them the service tells of.

Built so far (#1240): #4 and #6, and #7 in tests (its live legs ran on #824's code, 2026-12-24). Of #5 the list of drafts and scheduled messages kept for the run; that a push names it when another device changes it hasn't been watched live, and until then such a change can show up to an hour late (TASK-0935's note). Open: #1, #2, #3, #5 and #8.
<!-- SECTION:NOTES:END -->
