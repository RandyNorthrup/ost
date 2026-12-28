---
id: TASK-1380
title: >-
  Deleting a post that went to several channels asks, and can delete it from all
  of them, as in Teams
status: To Do
assignee: []
created_date: '2026-12-28T03:54:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in Teams on 2026-12-24 (TASK-1030's notes): deleting a post that went to several channels asks "Delete this message?" with the choice "Delete it from all 2 channels". Ticked, Teams sends DELETE {csa}/v1/teams/users/me/crossposts/{crossPostId}, answered 204, and the post leaves both channels.

OST deletes the one copy that was picked, without asking and without that choice (read in main's code on 2026-12-28, not run): the copies in the other channels stay, and each has to be found and deleted by itself.

Read in the code of Teams 26334 on 2026-12-28, not seen live:
- Without the tick it is DELETE users/me/crossposts/{id}/channels/{channel}?senderObjectId={author}, for that channel alone.
- The buttons are "Yes, delete" and "Cancel".
- Deleting from all channels can miss some. A 207 answer has failedChannelIds, each channel with its HTTP status; the post then says "Failed to delete from N channels." (or "Failed to delete." for one channel alone), with a retry for the statuses 408, 409, 412, 429 and 500, as TASK-1335 reads it for a post that didn't reach every channel.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Deleting a post that went to several channels asks first, with the choice to delete it from all of them; any other post is deleted as before
- [ ] #2 With the choice ticked it goes from all its channels, without it from this one alone
- [ ] #3 Channels it couldn't be deleted from are named by the post, with Retry where that may help
- [ ] #4 Tests for each point, red without the change
<!-- AC:END -->
