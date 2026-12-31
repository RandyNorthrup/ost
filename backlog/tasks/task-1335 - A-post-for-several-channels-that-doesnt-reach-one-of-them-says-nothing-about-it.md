---
id: TASK-1335
title: >-
  A post for several channels that doesn't reach one of them says nothing about
  it
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T17:53:00Z'
updated_date: '2026-12-28T11:53:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not run; 0.6.9 has it too. The service's answer to a post for several channels has a list of the channels it didn't reach (failedChannelIds, captured in Teams on 2026-12-24, empty there; TASK-1030's notes). OST reads only the post's id from the answer (new_cross_post, src/api/messages.rs), so the person believes that the post is in every channel.

What Teams shows then hasn't been seen: to read in its code, since it's hard to bring about.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What Teams shows for a post that didn't reach every channel is in the notes, with where it was read
- [x] #2 OST says which channels a post didn't reach, as Teams does
- [x] #3 A test with an answer that names a failed channel is red without the fix
- [ ] #4 The line, its list of channels, Retry and Cancel are looked at beside Teams with a post that misses a channel
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read in Teams' code what a post, its edit and a retry answer and show when a channel is missed.
2. Keep what the answers name, for the account signed in.
3. Show it at the post, with Retry and Cancel.
4. Look at it beside Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What Teams 26334 does, read in its code on 2026-12-28 (not seen live, it is hard to bring about):
- The answers to a new post for several channels, to its edit, and to a post that is given other channels later all have failedChannelIds, the channels by id, each with its HTTP status (shared worker, module 93789; the jobs MessageCreateCrossPostJob, MessageEditCrossPostJob, MessageConvertToCrossPostJob). Teams keeps it with your own copy of the post, on this device.
- That copy says "Failed to post in N channels.", an edit's "Failed to edit to N channels.", on its name line where a refused delete says so. Hovering it lists the channels by team under "Failed to post in" (page chunks 70380, module 957894, and 299105, module 652084).
- The post's row of actions then has "Retry post in N channels" and "Cancel post in N channels" (an edit: "Retry for", "Cancel for") instead of its usual ones. Retry shows only when one of the statuses is 408, 409, 412, 429 or 500.
- Retry of a post is POST users/me/crossposts/{id} without a body, its answer read the same way; Retry of an edit saves the post again to all of its channels. Meanwhile nothing is said. Cancel only takes the words away.

Built so far (#1266): 2026-12-28, #1 to #3.
- src/api/cross_post.rs keeps what each answer names, by the cross-post's id, in one state file of the account's (missed-channels). It goes at sign-out and when another account signs in; an answer that comes after that isn't kept.
- MissedChannels.qml and MissedChannelsButtons.qml show it in a channel's posts and in a post's own view.

Three differences from Teams, in the spec too:
- The channels are in a tooltip, not a popover.
- The post's replies line stays where it is, because hiding the way to the replies helps nobody.
- After an edit, Retry also asks for a channel the edit had added and missed, and leaves out one it had taken out. Teams asks only for the channels that already have the post.

Retry of an edit saves the stored post as it is. The first version sent it through the step that puts back what an editor leaves out, which would have doubled a recorded clip (found in #1266's review).

Not built: a delete that doesn't reach every channel. Teams has "Delete it from all channels" for such posts, which OST doesn't offer.

Tests: src/api/cross_post_tests.rs (an answer that names a channel for a post, an edit and a retry; an edit tried again twice with a clip in it, and with a channel added and one taken out; the list after a restart, a sign-out and a late answer), desktop/tests/tst_missed_channels.qml, and the sign-out's test, which now compares what is held by name. Each of the drills turned its own tests red.

Open: the look beside Teams (#4). The words, the buttons and the requests come from its code.
<!-- SECTION:NOTES:END -->
