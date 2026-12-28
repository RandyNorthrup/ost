---
id: TASK-0909
title: 'Start-up: the 48: streams read when they are shown, not at start'
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-19T10:01:00Z'
updated_date: '2026-12-28T10:58:00Z'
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
- [x] #4 A test or coverage flow counts the start's stream reads
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read only: who reads the 48: streams at start, what is kept, the push and the stale check (done; plan approved by the coordinator 2026-12-25).
2. The open question (s0909, 09:00 UTC): does OST's list request carry each 48: stream with a field that moves when a saved message is un-saved.
3. Not depending on it: the duplicate start loads in ChatList/MentionsView go; kept Activity items never announce (banners, sounds, meeting wake, missed count); the kept file gains the feed and the Quick views counts under the same owner rule; the start's stream reads counted by a test.
4. Depending on it (s0909 answered it for 48:saved only): 48:saved's start read is skipped when its row's id AND version equal the kept ones. Its version comes from the list slices the start reads anyway (today the start follows backwardLink through the older slices, where 48:saved sits); no page is fetched for it alone, since one extra page costs more than the read it saves, and without its row it is read. 48:threads, 48:mentions and 48:reminders are read as before until each is measured. The horizon alone recounts the badge from kept items; reminders due while closed show at a kept start.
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

- s0909 (2026-12-25 11:52-12:01 UTC; the probe build on testpc1, ost-test1; lists A, A2, B and C valid, 0 throttle lines, settled 300 s): every 48: row in the conversation list carries /version, /lastUpdatedMessageVersion, /lastMessage/version and /threadProperties/version (/properties/version absent). At start the first page held 48:calllogs, 48:drafts, 48:notes and 48:notifications; 48:saved, 48:threads, 48:mentions, 48:tagmentions and 48:callqueuelogs came only in the older slices (12, through backwardLink); 48:reminders had no row. Saving a message brought 48:saved onto the first page (a NewMessage push on 48:saved). Un-saving it moved 48:saved's /version, /lastUpdatedMessageVersion and /lastMessage/version (id, sequenceId and composetime the same), with a MessageUpdate push on 48:saved. The other four streams stayed the same in every field through nothing done, the save and the un-save. The server's saved state read right after the save came back empty: not judged.
- Decided (coordinator, 2026-12-25): the read is skipped on an equal id AND version for 48:saved only; 48:threads, 48:mentions and 48:reminders are read as before until each has its own measurement. A missing row (48:reminders, or 48:saved outside the slices read) means "read", never "unchanged".

Built so far (#976): part 1.
- The kept start file (chat-list.json) also keeps the Activity feed's first page as shown and its read position, under the same owner (taken on the GUI thread; written off it, at most once per 30 s). A start shows the list, the feed and the badge at once; what was kept is never announced (banners, sounds, the meeting chat's wake-up, the missed count).
- Followed threads are no longer read again when the teams come in, nor mentions for a feed change without a new mention; a read from a sign-in that has ended lands nowhere.
- An account's views go with it: at a refused sign-in, and in one sealed block before another account's load (drafts sealed, the account before's windows closed, its views dropped, then this account's drafts opened).
- What was kept of a meeting's chat shows only with the account's masks known.
- Live, k0909 (2026-12-25 14:46-14:53 UTC, linuxlt, ost-test3, the harness build of c2e48fba5): A, B and C VALID. The kept list and feed showed at 3.05 s with no network from the process start and no read came; with the network, the first show at 2.97 s and the first read at 4.28 s.
- Open: leg D (after a sign-out shown to have gone through, the kept file is gone and the next start shows neither the kept list nor the feed). k0909's D was INVALID: the sign-out restarts OST and the proof read the old process. k0909d, booked 2026-12-25 21:00-21:15 UTC, reads it again.
- Open: AC #2 to #4 (PLAN item 4: the stale check, 48:saved first).

- At an account change (another account's load, or a refused sign-in), after the boxes kept their text: every open popup closes but a call window's, the sign-in page's and the sign-in's own; the main window's posts list closes its reply boxes; the Followed and Activity thread panes empty their box and let go of the post. Another account's load keeps nothing first: that account's sends and drafts all go before the load (0.6.1).
- Another account's remaining views (dialogs' and views' rows from feeds not emptied, the calendar, calls list, people and files, a call of the account before): the restart when another account signs in, a change of its own. It must be in the same release as this part.

A refused sign-in: what each compose box keeps at draftsDue, before the drafts are sealed and the windows close (Codex on #976). What is kept under the same key already stays: the box's text first, the kept one whole after it, the pictures of both; the same text again is kept once. The box's own quote, delivery option and schedule win over the kept ones, which stay where the box set none. The joined draft comes back in its box with that schedule shown on it, as a kept draft's schedule always is, so a time isn't lost or used unseen.
- A chat's, a channel's or a meeting chat's box (Conversation: the main window, a chat's own window, Chat in a window of its own, a call's chat pane, a tab's conversation): yes. Its 400 ms save is made at once, a channel's new post and an announcement with their fields.
- A reply in a posts channel's thread (PostThread: its own window, Activity's and Followed threads' post view, a channel's post view): yes, under "{channel};messageid={post}" with its quote, delivery option and schedule. The thread opened again takes it.
- A reply box under a post in a posts channel (the main window or a channel's own window): yes, the same. Two boxes of one post (this one and the thread's window) are kept together.
- A new post in a channel's own window: yes, as the channel's draft with the post's fields, a title or headline alone too, beside a draft the channel holds.
- A picture alone in a box: yes. A picture is a character of the box's text (U+FFFC), so its text isn't empty and its pictures go with it.
- A new chat not started yet (New message): no. There is no chat yet to keep it under; closing its window by hand loses it too.
- A message's edit in progress: no. An edit is kept only when Done couldn't save it; the message itself is unchanged and the edit can be made again.
- A banner's quick reply: no, as when the banner times out or is closed: a quick reply is never kept.
- An event not saved yet in Calendar's form: no. It is kept nowhere; the refusal closes the form with it.
- Files, cloud files, a poll or an app's card in a box: no, a draft can't hold them. They stay with a box that stays open (the main window's isn't closed by a refusal); a window that closes takes them with it. The files themselves are untouched and can be attached again. Saying so on the sign-in page would need every box to report what it held: not in this change.

- The box's own draft (it took it, or an earlier refusal kept it as its own, and the draft is still the text it had) is replaced as a whole, its options with it: a quote or time taken and then removed doesn't come back. A channel window's new post never owns the channel's draft. A box that doesn't own the draft never replaces it: the draft is left as it is only when it holds all of the box (its text whole or as the first or last part, each picture, its formatting, its post fields, no option set otherwise; an option it lacks is taken from the box), else both are kept whole, the box's first.
- Two posts' fields (the main window's box and the channel's window, both with a title): the kept ones stay and the box's title goes before its text; the box's theme, picture, reply permission and cross-post don't.

Built so far (#1267): part 2, 48:saved and the Quick views' counts.
- The start file (chat-list.json) also keeps the Quick views' counts as last shown: saved, followed and of them unread, unread mentions, reminders due. Numbers alone, for their account only, with the id and version 48:saved's row had. They show at once at the next start, each until its own read, and nothing is announced for them.
- #2 for Saved: 48:saved is read at a start only when its row in the chat list has another id or version than the kept one, or when that can't be told (no row, no version, no list read yet, slices older than a day, a push or a write here since). 48:threads, 48:mentions and 48:reminders are read once per start on purpose: their rows weren't measured with a change. So #2 stays open for those three.
- #4: the flow start-again counts the reads over four starts (first, list unanswered, row unchanged, version moved).
- Limits: with more than about 50 chats changed while OST was closed, the row can be missed until the slices are a day old (TASK-0908's limit); Saved shows no number, so one row at most is there or not. While chats and channels are listed separately, kept channel mentions count under Chat until the mentions are read.
- Run in the cloud on the code before its rebase (2026-12-28): 6894 tests, both clippys, the start-up guard and the 21 flows green; nine drills each turned the tests red that were named before.
Still open: #2 for the three streams above, and #3's live look, side by side with Teams:
- the counts at once after a start, no banner and no sound for them;
- a message un-saved on another device while OST is closed: does 48:saved's row come onto the list's first page, and is Saved right after the start;
- optional, for a later task: note 48:threads', 48:mentions' and 48:reminders' rows (id, version) before and after each change: a reply in a followed thread, read, edited, deleted, unfollowed; a mention, read, unread, edited out, deleted; a reminder set, due, completed, removed (does it get a row at all?). First five minutes with nothing done. If each change moves the version, those three reads at the start could go too.
<!-- SECTION:NOTES:END -->
