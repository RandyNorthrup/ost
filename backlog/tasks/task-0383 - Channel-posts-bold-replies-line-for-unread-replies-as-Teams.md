---
id: TASK-0383
title: 'Channel posts: bold replies line for unread replies, as Teams'
status: Done
assignee:
  - '@tchI'
created_date: '2026-11-28T07:19:00Z'
updated_date: '2026-11-29T17:45:00Z'
labels:
  - desktop
  - channels
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from TASK-0380 (PR #83). Teams draws a post's 'Open N replies from …' line in bold when the post has replies you haven't read; OST doesn't track unread replies per post there. Also not tried live: Share to Outlook in a Threads-layout channel (a different draft type).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A post's replies line is bold exactly when Teams shows it bold (unread replies), and returns to normal once they're read
- [x] #2 Share to Outlook from a Threads-layout channel creates the same draft Teams creates (checked live, draft deleted after)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (733522 response summary, 763654 `$p`, replychain store): bold = newest hidden reply (mostRecentOverflowMessage) after the L2 bookmark, else after L1 (channel CH) and L2 (rcmetadata ch), not yours, L2 not expired.
2. ChannelPosts: repliesUnread(g) + DemiBold; Conversation passes the channel's read horizon at open (backend chatReadTo).
3. PostThread: opening a post's conversation writes rcmetadata ch (and clears chb), as Teams.
4. Live: replies from OST Test 3 in OST Test Team, ost-test1 in Teams (winpc) vs OST (testpc1) side by side.
5. Share to Outlook in Threads layout: capture Teams' request (bodyType SingleMessage, messageId) and draft; OST via --embedded-apps-test=sto on the channel; delete drafts.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (Teams 26304 bundles + winpc Teams as ost-test1, read over CDP, 2026-11-29):
- 733522 response summary: the line is bold (isResponseSummaryBolded, computed weight 700) when 763654 `$p` says the post's mostRecentOverflowMessage (the newest reply hidden behind the line, before the 3 shown) is unread: after the L2 bookmark (rcmetadata chb) when set; else, unless the L2 horizon expired (180 days), after the channel's L1 horizon, after the post's L2 horizon (rcmetadata ch) and not yours.
- L1 is the channel horizon as Teams read it when the channel opened: Teams PUTs consumptionhorizon to the newest message at once, yet the line stays bold until the channel is opened again.
- Opening the post view PUTs rcmetadata/{root} {ch: newest message}. While a post is shown in the channel, Teams' PostReplyL2CHUpdater (118491 529057) also marks its replies read when none of the unread ones is hidden (seen: {ch} written as the first reply arrived).
- Share to Outlook in a Threads-layout channel: GET {mt}/beta/shareToOutlook/GetEmailIdForConversation?threadId=<channel>&messageId=<message>&locale=en-us&bodyType=SingleMessage; draft "OST Test Team > OST threads test: channel conversation from Microsoft Teams" with the message; closing discards it (Drafts empty afterwards).

Built: ChannelPosts.repliesUnread + bold weight; backend chat_read_to (horizon at open) bound as channelReadTo; PostThread marks the chain read (ch, clears chb) on open; ChannelPosts.markShownReplies mirrors PostReplyL2CHUpdater; harness --replies-watch[-open]; CHROWS line logs bold; sto embed test opens channels and logs the request.

Live (testpc1 WSLg OST as ost-test1 beside winpc Teams as ost-test1, posts and replies by OST Test 3 in OST Test Team > General, "OST TEST 383 ..."):
- New post with 5 replies after both had the channel open: Teams bold (700), OST bold. OST opened the post: OST wrote ch, its line normal; Teams normal once the channel reloads (its open view keeps the old state).
- First post (5 replies) bold in Teams on opening the channel and normal after opening its replies, as OST's rule gives.
- Replies trickling in while OST shows the channel (2 then 3): OST marked them read, line normal; Teams the same on opening.
- Share to Outlook on "Release notes 0.3 ..." in OST threads test: OST asked the same threadId/messageId/bodyType SingleMessage as Teams, Outlook showed the same draft, closing discarded it; ost-test1's Drafts empty after both.

Not verified live: Mark as unread's bookmark path (follows the code). Seen but outside this task: for post 1795633810153 Teams says "Open 4 replies from you", OST "Open 4 replies from you and OST Test 2" (OST Test 2 wrote one of the shown replies); the names come from Teams' recentUsers, not yet traced.

Codex review (PR #92): read marking only while seen — the post view marks its chain read only in the active window (catches up when it is active again); a shown post marks its replies read when it comes into view (about a second after it appears, scrolled in, or the window active again), not as each reply arrives, which matches Teams (on winpc it wrote ch once, for the first reply of a burst). Re-checked live: a 5-reply burst while both had General open is bold in Teams and OST; opening it in OST makes OST's line normal.

Codex review 2: the list makes its delegates again on every message change, so "came into view" is kept on the posts view (forgotten when the view, the window or the channel changes) and the one-second look runs there. Re-checked live: a post with 5 replies 3 s apart while both had General open is bold in Teams and OST.

Codex review 3: the delayed look checks the card is still on the screen (ListView.itemAtIndex), and a card that really left the screen comes into view anew when it is back. Re-checked live (eighth test post, 5 replies 3 s apart): Teams and OST show the same weight.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Channel replies line bold for unread replies as Teams (newest hidden reply after the channel's read horizon at open and the post's rcmetadata ch/chb); opening a post marks its replies read, and posts shown with all unread replies visible are marked read as Teams' PostReplyL2CHUpdater; Share to Outlook in a Threads-layout channel checked live against Teams (same request and draft, discarded). Harness --replies-watch.
<!-- SECTION:FINAL_SUMMARY:END -->
