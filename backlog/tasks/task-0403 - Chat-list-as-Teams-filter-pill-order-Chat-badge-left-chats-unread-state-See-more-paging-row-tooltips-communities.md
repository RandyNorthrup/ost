---
id: TASK-0403
title: >-
  Chat list as Teams: filter pill order, Chat badge, left chats' unread state,
  See more paging, row tooltips, communities
status: Done
assignee:
  - '@t403'
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-11-30T08:40:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).

Built so far: the pills, More filters and their shortcuts (TASK-0045, ChatList.qml pillDefs); the Communities pill, New storyline post, Your communities and Join communities (opens Viva Engage through the embedded web app, Main.qml communities entry); Teams' paging rules are written down in docs/spec/chat-list-and-header.md (Chats: first 25 / 20, See more 25) but not built; the rail badge is Main.qml unreadChats (chatList.chats with unread && !muted). Search already reads Viva Engage communities (TASK-0105, 688f8fa5).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 C-01: The combined list's first pill row is Unread, Channels, Chats, with Meeting chats, Unmuted and Communities under More filters, in Teams' order whatever the QML engine's sort does, checked side by side
- [x] #2 C-02: The Chat badge on the app bar counts only the unread chats (and unread mentions) Teams counts, never hidden or unlisted chats such as breakout rooms' chats, checked side by side
- [x] #3 C-03: A group chat you left that has activity after you left is unread (Unread filter, bold, badge) when Teams shows it unread, checked side by side
- [x] #4 C-04: The Chats section shows Teams' first page (25, or 20 with a Meeting chats section) and a See more row with the count of unread chats below it; each See more adds Teams' next page, checked side by side
- [x] #5 C-05: Hovering a chat, team or channel row shows Teams' tooltip (the name; for a channel the name and its type, e.g. Standard), checked side by side
- [x] #6 C-06: The Communities section lists the Viva Engage communities you belong to, and picking one opens its community page (header card, Conversations / About / Analytics / Events, the post box, the side panel) as Teams does, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 bundles (shared worker resolvers, simple-collab tooltip, badge publishers) and live Teams (winpc desktop; Teams web as ost-test1 and OST Test 2 in my own headless Chrome on linuxlt).
2. C-01: explicit pill order per view (no unstable sort); More filters rows wrap.
3. C-02: Chat badge = listed unread unmuted chats (not unlisted/hidden) + quick view counts (Teams mvt/getSliceCount).
4. C-03: Teams' unread rule (any message kind, control messages by initiator); left group chats stay listed.
5. C-04: Chats paging 20/25 + See more 25 with the unread count; Communities 10/10.
6. C-05: Fluent row tooltips (title; channel type; team visibility) at Teams' position and delay.
7. C-06: communities from the CSA v3 sync (engageCommunities), rows, and the community page (Engage teams-branded-exp in the Teams app host).
8. Unit tests (Rust), harness --chatlist-parity-test, spec update, live side-by-side checks, PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (2026-11-29, Teams 26304 bundles from winpc, read on linuxlt; Teams web as ost-test1 and OST Test 2 in my own headless Chrome on linuxlt):
- Pills: live combined order Unread, Channels, Chats | Meeting chats, Unmuted | Communities. OST sorted pillDefs with a comparator returning 0 (unstable in V4).
- Badge: shared worker mvt = getChatPillCountIds (folder chats unread, !muted, !hidden with enableExcludingHiddenChatsForBadgeCount) + getSliceCount (mentions, tag mentions, followed threads).
- Unread: 37184 V/j: lastMessage time > horizon and author != me, any message kind, control messages by <initiator>. Left group chats stay listed (OST TEST 348 invite/invite B/ost for ost-test1 and OST Test 2).
- Paging: znn/pnn/ewe: 20 when hasUserEnabledMeetingChatSection or hasUserEnabledMutedChatSection on or unset, else 25; See more +25; communities 10/10; selectedIdHint appended; See more badge = remaining unread unmuted.
- Tooltip: 158033 SimpleCollabLeftRailListItemTooltip, 1250 ms, above/end/crossAxis=width; measured on Teams web.
- Communities: CSA v3 sync engageCommunities; page = engage.cloud.microsoft/teams-branded-exp/groups/{id}/all iframe for app 683f3525 (whole page is Engage web, incl. header and tabs).

Live checks (2026-11-30 UTC, OST harness build on linuxlt, --chatlist-parity-test, ost-test1 = profile spatest; Teams desktop on winpc read over CDP, Teams web as ost-test1 / OST Test 2 in my own headless Chrome):
- C-01: OST pills unread, channels, chats | meetings, unmuted | communities (2 More filters rows) = winpc screenshot and live ECS simpleCollabLeftRailFilterPillsLayoutOrderForCombinedMode.
- C-02/C-03: OST Chat badge 3 (OST TEST 348 invite, invite B, OST TEST 400 meet now; Room 1 breakout chats left out) = Teams desktop badge 3 on winpc; OST TEST 348 ost (own AddMember) read in both.
- C-04: OST Chats 20 rows + See more 2 = winpc "See more 2"; See more adds 25 (46 rows). See more row measured on winpc DOM (28 tall, 14/20 700 #5B5FC7 at 36, badge 16 at 12 from the end).
- C-05: tooltips: chat 165x28 left edge at 261 (Teams 262 = W-58), General/Standard 65x38 (Teams 68x38), team Public/Private, community title; 1250 ms.
- C-06: Communities row "OC OST Test Community" (pumpkin initials as Teams); picking it opens Viva Engage's teams-branded-exp page in the app host (APPHOST success): header, Conversations/About/Analytics/Events, cover card, post box, People / Pinned files / Community resources, identical to Teams web.
- The community page needs a browser sign-in (NAA): the test2 profile was signed in another way, so its page shows Teams' error page; spatest works.

Codex review fixes (PR #124): communities refresh every minute (backend re-syncs after 10 min); Manage team/channel and team pages close the community page; See more and community rows in Up/Down keyboard navigation (Enter/Space); Chat badge part by layout (splitView), not the pane shown; communities picked in a popped-out Chat/Teams window open in the main window; picking an unread community marks it read (CSA EngageCommunity/MarkAsRead with the 19:…@EngageCommunity id, checked live).
Later check (2026-11-30): OST counted one unread mention that Teams on winpc no longer did (Teams 2, OST 3): the mention's read state in the activity feed lagged Teams' slice, not the badge rule.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The chat list now matches Teams desktop for the six scope C gaps (C-01 to C-06).

Changes:
- C-01 pill order: an explicit order for each view (combined: Unread, Channels, Chats, then Meeting chats, Unmuted, Communities). The old .sort() with a 0 comparator was unstable in the QML engine. More filters wraps its overflow into rows as Teams does.
- C-02 Chat badge: counts listed chats that are unread, unmuted, not hidden and not left out (so no breakout room chats), plus the quick views' unread mentions and followed threads. This is Teams' getChatPillCountIds + getSliceCount; split Chat counts only mentions in chats.
- C-03 unread rule (api::messages::is_unread): Teams' worker rule. Any kind of last message after the horizon counts. A control message's author is its <initiator>. With the live enableRemoveCustomMsgFromMeBolding, your own non-control messages past the horizon count too. Group chats you left stay listed (api::chat::unlisted); meeting chats you left stay out.
- C-04 paging: Chats shows 20 (25 when the meeting and muted sections are explicitly off), then See more with the unread, unmuted count still below it; each See more adds 25. Communities page 10 at a time. The open chat stays on the page, and a new filter starts again from page one.
- C-05 tooltips: Teams' list item tooltip (1250 ms; title; channel type Standard/Private/Shared; team Public/Private/Secret) at Teams' position and in Fluent's style. ListTeam gains `secret`.
- C-06 communities: api::chat_sync::engage_communities reads engageCommunities from Teams' CSA v3 sync (clean, then a delta at most every 10 min), exposed as communities_json. Rows show initials as Teams does. Picking one hosts Viva Engage's teams-branded-exp community page for app 683f3525 beside the list, as Teams does (the whole page is Engage's).
- Spec: docs/spec/chat-list-and-header.md (paging, pill order, unread rule, tooltip, badge, left chats, communities).

Tests:
- Rust: unread_counts_any_message_by_someone_else_as_teams_does, a_sync_names_your_communities, teams_leaves_out_lobby_breakout_and_left_chats (left group chat).
- Harness: --chatlist-parity-test=<dir> (CLPARITY lines and clp-*.png).
- Live, side by side with Teams desktop on winpc and Teams web: see the notes.

Not verified: a community with a custom picture (OST shows initials; the test community has the stand-in); the See more chevron's hover state; the tooltip of channels in Favorites or your own sections (same code path).
<!-- SECTION:FINAL_SUMMARY:END -->
