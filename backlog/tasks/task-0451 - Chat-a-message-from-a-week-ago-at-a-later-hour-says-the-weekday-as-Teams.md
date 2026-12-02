---
id: TASK-0451
title: 'Chat: a message from a week ago at a later hour says the weekday, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T12:45:00Z'
updated_date: '2026-12-02T14:08:00Z'
labels:
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while doing TASK-0450 (2026-12-02). Teams 26304 writes a message header and a call row with its message date format (866788 `r6`), whose weekday rule counts whole days (date-fns differenceInDays): on winpc at 3:35 AM on 12/2 a post from 11/25 8:07 AM reads "Wednesday 8:07 AM". TASK-0450 made the post view (MessageHost.conversationStamp) count that way. A chat's headers (Conversation.stamp) still count calendar days, so a message 7 calendar days back at a later hour than now shows the date ("11/25 8:07 AM") where Teams shows the weekday.

Built so far: the rule itself is in MessageHost.conversationStamp (TASK-0450).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A chat message (and call row) from 7 calendar days back at a later hour than now shows the weekday and time, as Teams does, checked side by side
- [x] #2 A chat's day divider names the weekday by the same whole-day rule as Teams' timestamp-divider (Yq)
- [x] #3 Search results use Teams' formats: message cards r6 with whole days, group chat cards and Find in chat without a weekday, as Teams' code
- [x] #4 The activity feed and the chat list match Teams' slice-item format (time today, M/d, M/d/yy; no weekday)
- [x] #5 Unit tests cover the 7-day boundary (desktop/tests/message_date.test.mjs)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304 code (web bundles loaded on winpc) for every message date: chat headers, call rows, dividers, search, Find in chat, chat list, activity feed.
2. Move the whole-day rule to desktop/qml/message_date.mjs; Theme.messageStamp formats r6; Conversation.stamp and MessageHost use it.
3. Fix the other places where OST differs from Teams.
4. Node tests around the 7-day boundary.
5. Live: --stamp-test on linuxlt (ost-test1) beside Teams on winpc for a test chat message 7 calendar days back at a later hour.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams' code: the web bundles winpc's Teams 26304 loads (teams.public.onecdn.static.microsoft, 2026-12-02), read only. 866788 `Yq`/`r6`: today, isYesterday, then the weekday while date-fns differenceInDays < 7 (calendar days only with isAvoidingAmbiguousWeekday, which no caller sets), then M/d (`YQ`) or M/d/yy (`Gv`).
- Callers per place: chat message header 453026 (`timestamp`, r6); chat call/control rows 624860 (r6); date divider 893740 `timestamp-divider` (Yq, isTodayVisible, isLongDate, from the message under it); search message card 70312 `cY` (r6, isTodayVisible false); search group chat card 70312 `V5` (time today, M/d, M/d/yy); Find in chat 252223 `tz` (time, "Yesterday, time", then M/d with no year ever); activity feed 854603 and the chat list (slice items' formatTimestamp): time today, M/d, M/d/yy, no weekday.
- OST: the rule is desktop/qml/message_date.mjs (calendarDays, wholeDays as date-fns differenceInDays, dayKind); Theme.messageStamp writes r6; MessageHost.conversationStamp and Conversation.stamp (chat headers, call rows, "Last reply", thread windows) use it; MessageHost.dayLabel uses dayKind; SearchView.when (message cards) is r6, so past a week it now has the time ("11/24 8:59 PM", was "11/24"); SearchView.chatDate for group chat cards; ActivityView.when = theme.sliceStamp (M/d/yy before this year); FindPane.when leaves the year out as Teams; r6 before this year is M/d/yy (was M/d/yyyy).
- Chat list (ChatList.stamp) already matched (time today, M/d, M/d/yy).
- Tests: desktop/tests/message_date.test.mjs (7-day boundary to the second, 8 days, yesterday late evening, year change, DST); passes under UTC, Los Angeles, New York, Kolkata, Lord Howe.
- Live, 2026-12-02 ~6:05 AM PST: OST (ghbuild harness 70e48f8 + this QML via OST_QML_DIR, linuxlt, ost-test1, own XDG_CONFIG_HOME, BROWSER=/bin/true, mic ost_t451_mic), --stamp-test over 29 chats: the OST Test 3 chat reads "11/24 8:59 PM" (8 days), divider "Wednesday", "Wednesday 8:34 AM", "Wednesday 8:36 AM" (7 calendar days, later hour), "Thursday 9:35 PM". Teams on winpc, same chat (DOM read over CDP, read only, and VNC shot): the same four headers and the "Wednesday" divider. Teams search (Messages): "Wednesday 8:34 AM" and "11/24 8:59 PM", as OST's SearchView.when now writes them. Teams was put back on OST test channel afterwards. Nothing was sent.
- No call row from 7 calendar days back at a later hour exists in ost-test1's chats, so the call row was not seen side by side at the boundary; it uses the same Conversation.stamp as the headers (the row's time Text and rowForTest).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A chat message from 7 calendar days back at a later hour than now now shows the weekday, as Teams does ("Wednesday 8:34 AM" on 12/2 at 6 AM for 11/25 8:34 AM). The other message dates follow Teams' code for each place.

Teams 26304 counts whole days (date-fns differenceInDays) for the weekday in its message date format (866788 r6/Yq). OST's chat headers and call rows counted calendar days.

Changes:
- New desktop/qml/message_date.mjs: calendarDays, wholeDays (as differenceInDays) and dayKind.
- Theme.messageStamp writes r6 from it. MessageHost.conversationStamp and Conversation.stamp (chat headers, call rows, Last reply) use it. Before this year it is M/d/yy, as Teams' Gv (was M/d/yyyy).
- Day dividers (MessageHost.dayLabel) use the same rule, as Teams' timestamp-divider.
- Search: message cards use r6, so they keep the time past a week ("11/24 8:59 PM", as Teams). Group chat cards: time, M/d, M/d/yy.
- Find in chat leaves the year out, as Teams. The activity feed uses the slice-item format (M/d/yy before this year). The chat list already matched.
- --stamp-test harness hook; spec table of each place's Teams source.

Tests: desktop/tests/message_date.test.mjs (7-day boundary to the second, 8 days, yesterday, year change, DST). Live: linuxlt OST beside Teams on winpc, same chat (OST Test 3) and Teams search, as ost-test1. No call row from the boundary exists to compare; call rows use the same function.
<!-- SECTION:FINAL_SUMMARY:END -->
