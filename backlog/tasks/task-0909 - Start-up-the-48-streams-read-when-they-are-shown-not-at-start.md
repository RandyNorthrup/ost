---
id: TASK-0909
title: 'Start-up: the 48: streams read when they are shown, not at start'
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-19T10:01:00Z'
updated_date: '2026-12-25T19:43:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/quick_views.rs
  - src/api/activity.rs
  - desktop/src/backend_chat.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's AC run (2026-12-19 09:25 UTC): OST's start read 48:saved, 48:threads, 48:mentions, 48:reminders and 48:notifications (and the notifications conversation's properties), Teams 26334's start none of them. Before changing it: how Teams fills the Activity badge and the Quick views counts at start without reading those streams (its bundle), so OST's badges and counts don't go blank or late. Target with the other start-up tasks (the older list slices kept, and the coverage agent's TASK-0902): start-up requests no higher than Teams', idle 0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' source for the Activity badge and the Quick views counts at start is found in its bundle and written in the task (with the module)
- [ ] #2 OST's start reads no 48: stream that Teams' start doesn't; each is read when its view is shown, or kept up to date from pushes
- [ ] #3 The Activity badge and the Quick views counts show at start as in Teams (not blank, not later), checked side by side
- [ ] #4 A test or coverage flow counts the start's stream reads
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read only: who reads the 48: streams at start, what is kept, the push and the stale check (done; plan approved by the coordinator 2026-12-25).
2. The open question (s0909, 09:00 UTC): does OST's list request carry each 48: stream with a field that moves when a saved message is un-saved.
3. Not depending on it: the duplicate start loads in ChatList/MentionsView go; kept Activity items never announce (banners, sounds, meeting wake, missed count); the kept file gains the feed and the Quick views counts under the same owner rule; the start's stream reads counted by a test.
4. Depending on it: one stale check per stream (id AND version equal skips, anything else reads); the horizon alone recounts the badge from kept items; reminders due while closed show at a kept start.
5. Red drills for each; side-by-side check (#3) in a booked slot.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334.1703.5459.7547's bundle (precompiled-shared-worker-a4bc541cdf3e6f62.js, the CDL worker; read 2026-12-19 on testpc2):
- The Activity badge and the chat/channel badges are counted from Teams' own kept store, not read at start: a local GraphQL schema in the shared worker has Query { unreadFeedItemsWithCount(filter), chatBadgeCount, channelBadgeCount } and Subscription { activityBadgeCountUpdated, chatBadgeCountUpdated, channelBadgeCountUpdated }, resolved from the kept feed items (MTMAUserActivityData.count).
- The activity feed (48:notifications) is read only when it is stale: ActivityFeedSyncUtils' syncActivityConversationIfNeeded gets the feed's conversation from the kept conversations, compares it with its sync state (and the message gap detector), and only then starts a LOW-priority conversation sync ("ConversationSync:ActivityManager-ActivityFeedStale"). During the push (long poll), MessagingSyncStrategy.handleStaleActivityFeedStream does the same when an update shows the stream moved on.
- New feed items arrive as pushes to 48:notifications (EventMessage NewMessage, threadtype streamofnotifications) and are kept.
- 48:saved: ReplyChainManager.syncSaveStateByClumpIdIfNotSynced and hydrateSavedStateForChatMessages read saved state per reply chain when messages are shown, behind CdlWorker.enabledSavedStateSync.
- At start, Teams' 120 s (TASK-0849's AC run, 2026-12-19 09:25 UTC) were 4 CSA requests (discover, discover/events, two updates: CSA's startupdelta "teams/users/me/updates") plus 3 conversations and 1 read horizon, with no 48: stream.
So for OST: keep the feed's newest version and the counts with the kept chat list, take the badge from them at start, and read 48:notifications only when the sync or a push shows it moved on.

2026-12-25: part 1 (the kept Activity feed and badge at start, read when shown) is PR #976, under review; its live run k0909d is booked 21:00-21:15 UTC today. #2-#4 stay open until it lands and part 2 is built.
- The kept Activity feed is shown through show_activity, so the name masking applies as for a read; masks live for one run today, so a kept feed shows no more than the first read after a start would. When #803 lands, look at this spot again (coordinator, 2026-12-25).
<!-- SECTION:NOTES:END -->
