---
id: TASK-0385
title: >-
  Go-to mode: meeting chats matched by their members, and Teams' stored top-N
  people
status: Done
assignee:
  - '@tchI'
created_date: '2026-11-28T08:00:00Z'
updated_date: '2026-11-29T17:26:00Z'
labels:
  - desktop
  - search
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from TASK-0382. Teams' go-to (Ctrl+G) also matches meeting chats by their members (gotoEnableRosterMatchForNamedGroups: chatTitle.longTitle), so "test" lists OST AUDITB 1; OST reads members for group chats only, not the ~150 meeting chats. Teams' go-to people come from its stored top-N (substrate-suggestions-manager people store, ItemRank order), which on winpc differed from the peoplecache People row OST uses (OST Guest 02 second vs ost-personal2-0238). Teams also listed the empty, never-read unnamed chat "OST and OST Test 3" high with no horizon and no UKB score; find what ranks it there.

Built so far (TASK-0382): go-to ranking as Teams' WEIGHTED_AFFINITY/NORMALISED_ZSCORES (match bucket, recency from the consumption horizon, UKB affinity), the interleaved top people, named group chats' member line and member-name match.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Meeting chats match their members' names in go-to as in Teams desktop
- [x] #2 Go-to's people are Teams' stored top-N in its order
- [x] #3 The unnamed empty chat's place in Teams' list is explained and matched, or documented why not
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304 worker go-to code and winpc IndexedDB (conversations, substrate-suggestions-manager people, ukb_all_scores).
2. Meeting chats: roster title (chatTitle.longTitle = all members incl. you, name order) from the CSA chat sync's members (<=50); group chats likewise incl. you; TitleBar matches group on name+roster, meeting on topic then topic+roster.
3. Top-N: Teams' store = peoplecache reply, ItemRank = place, MRI-keyed, refreshed after 24h; OST persists the reply per profile and go-to uses it.
4. Empty unnamed chat: explain from code + IDB; tie order = conversation store (id) order.
5. Live compare go-to lists with winpc Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (Teams 26304 worker bundles; winpc Teams as ost-test1: IndexedDB read over CDP, go-to typed through CDP, 2026-11-29):
- Roster match: a group chat's go-to title is "<name> <chatTitle.longTitle>", a meeting chat's titles are its topic, then "<topic> <longTitle>". longTitle is every member's full name, you included, sorted by name, joined ", " (OST AUDITB 1: "OST Test 1"; the unnamed chats: "OST Test 1, OST Test 2, OST Test 3"). Meeting chats get it from the members Teams' chat sync lists (no title for more than maxMembersForMeetingForTitleCaching, 50).
- Top-N: substrate-suggestions-manager `people` = the scenarioNameForSubstrateTopN ("peoplecache") reply for an empty query, Size 500, ItemRank = place in the reply, keyed by MRI (no-MRI entries dropped, their rank left unused), refreshed only when older than topNSuggestionsCacheExpiry (864e5, checked hourly). On 11-28 the store dated from 11-27 12:19 PST (OST Guest 02 second); after its refresh (11-28 12:22) it had ost-personal2-0238 second, as Substrate answered. So the PR #86 difference was Teams' day-old store.
- The unnamed empty chat: ukb_all_scores holds only AffinityMean {UU,UC,UGC,UT: 0}, and the chat has no horizon ("0;0;0" or none), so its weighted score is the match part only. Teams' sort is stable over candidates in match-bucket then conversation-store (id) order, so equal scores keep id order: "and" lists the five unnamed "OST and OST Test 3" chats by id, then "OST TEST 228 cast and join". Today Teams' lists for "", "ost", "3", "test" don't show it at all (chats with any horizon score above it); OST now breaks ties the same way.

Built: chat_sync members_from/synced_members; chat list member_names = roster title (group chats and meeting chats from the sync, <=50); TitleBar Teams' titles and tie order; search::top_n_reply/top_n_store/goto_people (persisted per profile, topn-people.json, ECS expiry/scenario), zero_state_people reads the store; backend gotoPeopleJson/loadGotoPeople; unit tests.

Live (testpc1 WSLg OST as ost-test1, --search-steps, beside winpc Teams within minutes): "", "test", "3", "ost", "and", "auditb", "release": the same rows in the same order in both, including OST AUDITB 1 for "test" (matched by its roster) and the five unnamed chats for "and". Top people: OST Test 2, ost-personal2-0238 in both.

Codex review (PR #92): the top-N store records whose it is (account object id) and another account in the same profile reads its own; a meeting chat whose roster version changes makes the next chat sync due (paced as before), so its roster title follows joins and leaves. Re-checked live: go-to "test" unchanged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Go-to matches meeting and group chats on Teams' roster title (every member, you included; meeting rosters from the chat sync), ranks ties in Teams' conversation-store order, and takes its top people from Teams' top-N store semantics (peoplecache reply, ItemRank, kept a day per profile). Same lists as winpc Teams for seven queries.
<!-- SECTION:FINAL_SUMMARY:END -->
