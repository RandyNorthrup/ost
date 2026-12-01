---
id: TASK-0413
title: 'Channels: @mention suggests the channel''s members as Teams'
status: Done
assignee:
  - '@t410'
created_date: '2026-12-01T08:18:00Z'
updated_date: '2026-12-01T10:19:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0409's Codex review (PR #128). OST's channel compose suggests only the channel, the team and tags: Conversation's ComposeBox turns the people directory off in channels (mentionDirectory: !isGroup && !isChannel, "Teams suggests only the members in group chats and channels"), but the members it would suggest are empty for a channel because backend load_chat_members skips @thread.tacv2 threads and the "chatMembers" events request refuses channels ("Not a chat"). The same applies to a threads channel's thread opened from Activity (activityChat, ownRoster) and Followed threads. Built so far: nothing loads a channel's roster; research Teams' channel mention source (team / channel members) first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Typing @ and a name in a channel's compose (posts and threads, the channel view, Activity's post view and Followed threads) suggests the channel's members as Teams desktop does, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams' channel @ source over CDP and in its worker code (channelEntityProvider, MentionsManager, UPS profilesearch).
2. Backend events request "mentionPeople": zero state = roster thread's first members (team thread for standard, channel thread for private/shared), query = user profile service search of that thread; no self, no bots, by name.
3. ComposeBox: mentionChannel → roster thread, debounced request, people listed before team/channels/tags as Teams; Add agent only for a bare @ in channels.
4. Hosts: channel view (posts/threads), PostThread (channel and Activity post view), channel window, channel thread chats (Activity, Followed threads, threads pane): no Everyone and not the selected chat's roster there.
5. Live check side by side with Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (winpc Teams desktop 26304, CDP on its worker + bundles 26304): a channel's @ goes through the worker's atMentions resolver → channelEntityProvider → MentionsManager.getMentions. Its roster thread is the team's (General's id) for a Standard channel, the channel's own for private/shared. With nothing typed: searchUsersFromCache → cached member MRIs, else chatService getFilteredThreadMembers(thread, not you/bots, 10). With a name: user profile service POST {userProfileService}/api/v1.0/teams/{thread}/users/profilesearch?top=15&includeDLs=false&includeBots=false&enableGuest=true {"keyword"} (seen on the wire for "@OST"). Results: no self, sorted by display name (TS, localeCompare) after affinity hints; then teams/channels, then tags. Add agent only for a bare @ (getStaticItems: no query).
- Teams on winpc, ost-test1, OST Test Team: "@" → OST Test 2, OST Test 3 (with emails), Add agent to the channel, Share someone's contact info; "@OST" → OST Test 2, OST Test 3, OST Test Team, the channels, OST test tag, Share. The same in the threads channel "OST threads test" and in its thread.
- Cause: no roster for channels (load_chat_members skips channels, chatMembers refuses them) and the directory is off in channels; channel thread chats used the selected chat's roster and offered Everyone.
- Fix: events request mentionPeople (api::channels::mention_people); ComposeBox.mentionChannel / mentionRoster with a 150 ms debounce and a per-box cache, people first; set in Conversation (channel and channel threads), PostThread and ChannelWindow.
- Live (linuxlt, OST as ost-test1, --tombstone-mention-test): the posts channel's compose, Activity's post view, a Followed thread's post view, the threads channel's compose and its thread as a chat all list OST Test 2 and OST Test 3 for "@" and "@OST", in Teams' order.
- Not matched (follow-ups): Teams also lists the team's other channels, and the team/channels/tags in a threads channel's thread (TASK-0416); L1's Reply in thread box has no @ picker at all (TASK-0417).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A channel's @ suggests its people, as Teams does.

Changes:
- api::channels::mention_people + events request "mentionPeople": the roster thread's first 10 members with nothing typed, else the user profile service's profilesearch of it (top 15, guests); never you or bots; by name.
- ComposeBox: mentionChannel → mentionRoster (team thread for standard channels, own thread for private/shared), debounced requests, people before team/channel/tags; Add agent only for a bare @ in channels, labelled for the channel in channel threads.
- Hosts: channel view (posts/threads), PostThread (channel, Activity, Followed threads), channel window, channel thread chats (no Everyone, not the selected chat's roster).

Tests: sort unit test; live side by side with Teams desktop 26304 on winpc in the posts and threads channels and a thread.
Follow-ups: TASK-0416 (other channels; team/channels/tags in thread chats), TASK-0417 (L1 reply compose).
<!-- SECTION:FINAL_SUMMARY:END -->
