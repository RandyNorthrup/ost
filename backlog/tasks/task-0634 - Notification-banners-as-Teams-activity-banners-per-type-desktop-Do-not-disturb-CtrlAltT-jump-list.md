---
id: TASK-0634
title: >-
  Notification banners as Teams: activity banners per type, desktop Do not
  disturb, Ctrl+Alt+T, jump list
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T03:38:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams shows a banner for each activity type whose Settings ▸ Notifications and activity choice is "Show in Activity and banner": mentions (Mention_Team, Visible_ChannelMention_v2, Mention_Tag, MentionInChat_Everyone, Mention_Person), replies (Reply, ReplyToReply), likes (Like, LikeInChat_v2), calendar and app activities (docs/spec/settings.md "Notifications and activity"). Its toast rule drops toasts under Windows Do not disturb when enableOSDnDSupportForCustomToasts is on (docs/spec/presence.md toast decision step 5; SS §10.4 opt-in toggle). Ctrl+Alt+T moves focus to the toast (SS §7). The taskbar jump list lists upcoming and ongoing meetings, Schedule a meeting and New chat (SS §7; on Linux: .desktop actions / the tray menu).
Gap items: docs/parity/gaps-shell-calendar-files.md §8 (4 items), §11.4 (1 item).
Built so far: Teams-style banners (TASK-0145, NotificationBanners.qml) for chat messages and @mentions in chats (backend_chat.rs:3547), meeting start (3883), reminders (2438) and calls; per-type settings saved as Teams saves them (TASK-0088, SettingsView.qml:1597); test notification, position and size; nothing reads the desktop's Do not disturb; the .desktop file has no Actions.

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reactions, channel replies, tag/team/channel mentions and app activities raise Teams' banner exactly when their Settings choice is Show in Activity and banner, checked live against Teams desktop with two test accounts
- [ ] #2 With the opt-in setting on, OST's banners are held while the desktop's Do not disturb (freedesktop notifications inhibition) is on
- [ ] #3 Ctrl+Alt+T moves keyboard focus to the newest banner
- [ ] #4 OST's launcher entry offers Teams' jump-list items (upcoming meetings, Schedule a meeting, New chat) where the desktop supports actions
- [ ] #5 Unit tests cover which activity types banner under each setting
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: "Show in Activity and banner" isn't honoured for reactions, replies, tag/team mentions and app activity (no banners for feed-only activity)
<!-- AC:END -->
