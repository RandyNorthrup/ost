---
id: TASK-0403
title: >-
  Chat list as Teams: filter pill order, Chat badge, left chats' unread state,
  See more paging, row tooltips, communities
status: In Progress
assignee:
  - '@t403'
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-11-30T07:08:00Z'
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
- [ ] #1 C-01: The combined list's first pill row is Unread, Channels, Chats, with Meeting chats, Unmuted and Communities under More filters, in Teams' order whatever the QML engine's sort does, checked side by side
- [ ] #2 C-02: The Chat badge on the app bar counts only the unread chats (and unread mentions) Teams counts, never hidden or unlisted chats such as breakout rooms' chats, checked side by side
- [ ] #3 C-03: A group chat you left that has activity after you left is unread (Unread filter, bold, badge) when Teams shows it unread, checked side by side
- [ ] #4 C-04: The Chats section shows Teams' first page (25, or 20 with a Meeting chats section) and a See more row with the count of unread chats below it; each See more adds Teams' next page, checked side by side
- [ ] #5 C-05: Hovering a chat, team or channel row shows Teams' tooltip (the name; for a channel the name and its type, e.g. Standard), checked side by side
- [ ] #6 C-06: The Communities section lists the Viva Engage communities you belong to, and picking one opens its community page (header card, Conversations / About / Analytics / Events, the post box, the side panel) as Teams does, checked side by side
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
<!-- SECTION:NOTES:END -->
