---
id: TASK-0450
title: 'Post view: a call row''s time says Yesterday or the day, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:48:00Z'
updated_date: '2026-12-02T12:46:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0442/TASK-0448 (2026-12-02). In a post's thread, Teams 26304 (winpc, ost-test1, TASK-0420's post in OST test channel, a 588 wide post window) writes yesterday's call rows as "Yesterday 9:23 AM   Meeting started" and "Yesterday 2:20 PM   Meeting ended: 31s", the day as its reply headers write it. OST's post view and thread windows write only the time ("9:23 AM   Meeting started"): PostThread's call row uses theme.time, not the conversation stamp its reply headers use.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A call row in the post view and thread windows writes its day as Teams does (Yesterday, a weekday or a date before the time), checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' date rule for call rows (control messages use 866788 r6, as message headers) in its loaded bundles on winpc.
2. PostThread call rows use MessageHost.conversationStamp; conversationStamp counts whole days (date-fns differenceInDays) for the weekday, as r6 does.
3. Live check beside Teams in the post view.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on winpc (own OST test channel pop-out, 588 wide, OST TEST 420 post): call rows read "Yesterday 9:23 AM   Meeting started", "Yesterday 2:20 PM   Meeting ended: 31s" (aria "Meeting started at Yesterday 9:23 AM").
- Teams' code (loaded bundles over CDP): control-message rows format their time with 866788 `r6`, as message headers: time today, Yesterday, the weekday while differenceInDays (whole days, date-fns) < 7, then M/d or M/d/yy. So 11/25 8:07 AM read "Wednesday 8:07 AM" at 3:35 AM on 12/2 in the posts list; OST's conversationStamp counted calendar days and would say 11/25.
- OST: PostThread call rows use MessageHost.conversationStamp; conversationStamp counts whole days for the weekday. Post and reply headers (PostThread, ChannelPosts, DiscoverView) already used it.
- Live (testpc2 WSL, test3, --post-view-check): the 588 x 493 thread window and the post view show "Yesterday 9:23 AM  Meeting started", "Yesterday 2:20 PM  Meeting started", "Yesterday 2:20 PM  Meeting ended: 31s", as Teams.
- Chat headers (Conversation.stamp) still count calendar days: TASK-0451.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A call row in the post view and thread windows now gives its day, as Teams does ("Yesterday 9:23 AM   Meeting started").

Teams writes control-message times with the same date format (`r6`) as message headers. OST's PostThread call row used only the time.

Changes:
- PostThread: call rows use MessageHost.conversationStamp, like the post and reply headers.
- MessageHost.conversationStamp: the weekday while fewer than 7 whole days have passed (date-fns differenceInDays, as Teams' r6), so a week ago at a later hour is still the weekday. This affects the posts list, post view and Discover headers.
- Spec: timestamps section.

Live check on testpc2 (thread window and post view) against Teams on winpc. Follow-up: TASK-0451 for chat headers.
<!-- SECTION:FINAL_SUMMARY:END -->
