---
id: TASK-0406
title: >-
  Channels and people as Teams: presence on posts, member-added events, profile
  and hover card availability, Profile tab
status: To Do
assignee: []
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-11-30T05:46:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 C-17: Channel posts' and replies' author pictures and your picture on Reply in thread show presence badges, as Teams does, checked side by side
- [ ] #2 C-18: Member-added events in a channel (e.g. the org-wide team's General) aren't shown as 'Unknown user added … to the chat.' posts; the channel shows what Teams shows (here its empty-channel welcome), checked side by side
- [ ] #3 C-19: The profile card's availability line reads as Teams' does: 'Last seen … ago' for Away as well as Offline, and 'Free on <date>' when the next free time is on another day, checked side by side
- [ ] #4 C-20: The hover card's availability box has Teams' Last seen / Free line, work hours and local time rows, checked side by side
- [ ] #5 C-21: The profile card's Profile tab has Teams' content (quick message, availability box, Contact information with icons and links), checked side by side
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: ProfileCard.qml (availability with 'Free at' and work hours from getSchedule, local time, Organization tab matching Teams), HoverCard.qml (status or 'Last seen' for offline people, Profile and Direct reports sections), Avatar's presence badge (used in chats and the post box card), ChannelPosts.qml / PostThread.qml post and reply rows.
<!-- SECTION:NOTES:END -->
