---
id: TASK-1467
title: A channel's notification opens its message in the channel, as in Teams
status: To Do
assignee:
  - '@compose-agent'
created_date: '2027-01-01T05:42:00Z'
labels:
  - notifications
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Picking a notification for something in a channel opens the channel at that message in Teams desktop (26334, read in its code, not looked at live): one way for all of them, a mention of you, of your team, of the channel or of a tag, a reply, a reaction, and a post or reply in a channel you follow.

OST does so for a mention of you only (TASK-1465). For the others it opens Activity with the item selected, so the message is one more click away.

Also read in Teams' code: it holds such a notification back only while that post's thread is in front of you. OST holds it back while the channel is open in the window you're in, whichever post it is about.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Picking the notification of a team, channel or tag mention, a reply, a reaction or a followed channel's post opens the channel at the message, in its post's thread when it is a reply, and marks the item read; an item without a channel message (added to a team, an app's) opens Activity as today
- [ ] #2 Looked at once in Teams with two test accounts: what picking a reply's, a team mention's and a reaction's notification opens, and whether one comes while the channel is open at another post
- [ ] #3 OST holds a channel's notification back in the cases Teams does, or the difference is written down with the reason
- [ ] #4 Tests: the mock flow for channel mentions also picks a reply's and a team mention's notification; red without the change
<!-- AC:END -->
