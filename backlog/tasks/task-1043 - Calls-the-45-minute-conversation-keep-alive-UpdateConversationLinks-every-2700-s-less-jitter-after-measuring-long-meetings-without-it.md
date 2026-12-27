---
id: TASK-1043
title: >-
  Calls: the 45-minute conversation keep-alive (UpdateConversationLinks every
  2700 s less jitter), after measuring long meetings without it
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-23T23:48:00Z'
updated_date: '2026-12-27T21:30:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams sends a joined conversation's notificationLinks link a keep-alive every conversationKeepAliveTimeoutSec (2700 s) less 10-20% random jitter: the full UpdateConversationLinks, the same request as after a new push address (calling-pluginless sendToUpdateConversationLinks(true), Teams 26334; corrected 2026-12-27, this said an empty body). A failure that may pass waits for the next one; any other drops the link. OST sends none. Measure first: in a meeting held 60+ minutes with OST and no keep-alive, do roster pushes still come (someone joining, muting, starting the recording after the 60-minute mark)? If they stop, raise this to high. Split from TASK-0914 (whose Trouter-URL-change part is done separately).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured: a meeting held past 60 minutes without a keep-alive, with roster pushes (join, mute, recording start) checked after the 60-minute mark; the priority set from it
- [x] #2 Each joined conversation gets Teams' keep-alive every 2700 s less 10-20% jitter, and it stops when the conversation ends
- [ ] #3 Tests on a paused clock with drills; live: pushes still arrive after the 60-minute mark
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (2026-12-27, one PR with TASK-1041 and TASK-1042): each joined conversation gets the whole UpdateConversationLinks again 2700 s less 10 to 20 % after its last answer, the share picked once per call, wherever the call is held. A failure that may pass waits for the next time; one for good drops the link. The end of the call ends it, a request that is out included. An answered one is in the debug log.

#2: the timing on Tokio's paused clock, the request against the test server, with drills, each red as predicted (cloud runs 1042 and 1042c).

Open: #3's live part (pushes after the 60-minute mark): booked for 2026-12-28 21:00-23:50 UTC, with an OST without the keep-alive beside it for #1. #1 also names the recording start. That isn't part of this look: it needs the recording's consent question answered and leaves a file to delete, so it gets a slot of its own.
<!-- SECTION:NOTES:END -->
