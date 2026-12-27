---
id: TASK-1118
title: A message with files sent again after a lost answer goes twice
status: To Do
assignee: []
created_date: '2026-12-24T19:30:00Z'
updated_date: '2026-12-27T01:35:00Z'
labels:
  - compose
  - files
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A message with files goes outside the outbox: once its files are uploaded, OST posts it with a new clientmessageid on every Send. If that post went out but its answer was lost (a timeout, a dropped connection), the message comes back into its box, and the next Send of the same message posts it again with a new id: the chat gets it twice.

Today OST warns but doesn't prevent: with maybe_sent it reloads the chat and the status text says the message may have gone. A refusal inside OST (the chat gate holding calls after a 429) sends nothing and is not this case.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams desktop's behaviour is recorded: what it does when a message with files is sent again after a lost answer (same id, a check, or a second message)
- [ ] #2 A message with files given back after a post whose answer was lost keeps its clientmessageid with it in the box
- [ ] #3 The next Send of that unchanged message uses the same clientmessageid and first looks for a delivered copy (as the outbox's replay does); found, it is taken as sent and not posted again
- [ ] #4 A changed text or changed files make it a new message with a new clientmessageid
- [ ] #5 Tests: an answer lost after the post (a delivered copy found: no second post), a refusal before the post (sent normally on the next Send), and a changed message (a new id)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in the code of Teams 26334.1703.5459.7547 on 2026-12-27 (file and character position; nothing tried live).
- Sent again, a message keeps its clientmessageid, files or not. Try again on a failed message sends the same message with its old id, its files with it: in a chat 211369-87ac3dd50a465b61.js, 229697; in a channel 70380-211436ae0fc16335.js, 70475.
- The automatic tries keep it too: the queue stores the whole send with its id and repeats it as it was. (precompiled-shared-worker-a4bc541cdf3e6f62.js, 9648742.)
- Files go through the same send as any message: Teams uploads what was picked offline first, then posts the message under the id it already has. (precompiled-shared-worker-a4bc541cdf3e6f62.js, 12620200 to 12623700.) No look for a delivered copy before the second post was seen there; the same id is what keeps it from showing twice.
- Not covered by reading: whether the service itself refuses a second post with the same id.

For compose, one live probe still open: does the chat service refuse a second post with the same clientmessageid (one message in the chat, or two)?
<!-- SECTION:NOTES:END -->
