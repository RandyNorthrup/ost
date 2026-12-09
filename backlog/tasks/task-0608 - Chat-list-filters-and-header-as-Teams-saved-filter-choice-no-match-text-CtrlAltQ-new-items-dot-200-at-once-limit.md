---
id: TASK-0608
title: >-
  Chat list filters and header as Teams: saved filter choice, no-match text,
  Ctrl+Alt+Q, new-items dot, 200-at-once limit
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-09T03:42:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/chat-list-and-header.md §1, §2.1, §2.2, §4):
- The chosen pills are saved (updateSimpleCollabStickyFilter, enableSimpleCollabFilterUserPreferences live on) and restored next session.
- A text filter with no match shows "We didn't find any matches." with Clear filters; screen readers hear "Filter active" ("You're all caught up!" is the Unread empty state only).
- Ctrl+Alt+Q toggles the Unmuted pill (its tooltip already names it).
- ··· More list options: aria "More list options. New items to try" and a dot badge while showDotAndBadge is on (first run, at most 7 days).
- New chat / Add people: at most 200 people added at once (250 per group already enforced).

Gap items: docs/parity/gaps-chat-messages.md §A2 (1), §A3 (1), §A4 (2), §A5 (1).

Built so far: pills, combination and overflow (TASK-0045, ChatList.qml:925-1016); Clear filters under the empty result (ChatList.qml:1193-1212); the 250-member checks (NewChat.qml:607-622).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The pill choice is saved where Teams saves it and restored on the next start (checked against Teams: a choice made in one shows in the other)
- [ ] #2 A text filter with no match shows Teams' "We didn't find any matches." with Clear filters and announces "Filter active"
- [ ] #3 Ctrl+Alt+Q toggles Unmuted
- [ ] #4 The new-items dot and aria label follow Teams' first-run rule
- [ ] #5 Adding more than 200 people at once is refused with Teams' message
- [ ] #6 Compared side by side with Teams desktop on testpc1/testpc2
- [ ] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: tags aren't searched (result kinds person/chat/channel/team/dl, NewChat.qml:691-699)
- [ ] #8 New items ▾ has New community where Teams shows it (enableCreateEngageCommunityEntryPoint; check the live flag)
<!-- AC:END -->
