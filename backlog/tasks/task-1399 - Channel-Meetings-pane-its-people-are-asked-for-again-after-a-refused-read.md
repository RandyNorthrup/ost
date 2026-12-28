---
id: TASK-1399
title: 'Channel Meetings pane: its people are asked for again after a refused read'
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-28T10:29:00Z'
labels:
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The channel's Meetings pane reads the team's members (channel-organizers) once, as it loads, and only while it has none. When that read is refused, nothing asks again: the pane shows its meetings, but "… invited you" is missing on their rows, Organizer suggests nobody until you type, and a meeting's page opened from the pane names the team as its organizer instead of the person. It stays so until the pane is opened again or one of its filters changes.

Seen on 2026-12-28 at 10:24 UTC with v0.6.9's code, OST just started and signed in: the chat service had throttled the account during the reads of the start, OST held its chat calls for 9 s, and this read was turned down inside that hold (HTTP 429, 6 s of the hold left). The meetings came. Eight minutes before, after another start, the pane had stayed without people as well; what that read was answered wasn't noted. main's ChannelMeetingsPane.qml asks the same way. The chat list has an answer to the same thing: it's read again once a hold is over (TASK-1031).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While the pane is open, its people are asked for again once the hold that refused them is over, or a while after another failure, not in a loop
- [ ] #2 Once they are there, they aren't asked for again for that channel, and an answer for a channel left meanwhile is dropped
- [ ] #3 A test where the first answer is a refusal and the second has the people, red without the change
<!-- AC:END -->
