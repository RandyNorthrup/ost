---
id: TASK-0725
title: >-
  Activity banners worded and badged as Teams 26304 toasts: account header,
  avatar badges, toast headlines
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-12T02:18:00Z'
updated_date: '2026-12-19T15:15:00Z'
labels:
  - parity
  - desktop
  - notifications
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Side by side on 2026-12-12 (Teams 26304 on testpc2 as OST Test 2, Light; OST on testpc1 WSL as OST Test 2, X11 banners; same activity from OST Test 3), the banners match in size, colour and timing, but differ in content:
- Header: Teams shows the account line (ost-test2@... - Secure Coa..., truncated) and, for some, a red badge; OST shows its app name.
- Avatar: Teams badges the sender picture with the reaction glyph (thumbs up) or a red @ mark for mentions; OST shows none, and once drew the initials over the photo (OST Test 3 @General).
- Headlines and place lines: a channel reply reads OST Test 3 replied in a thread (OST: replied to message); a channel mention reads OST Test 3 @mentioned OST Test Team in General (OST: mentioned General); a chat reaction is in Chat with OST Test 3 (OST: In chat with you).
Teams words its toasts in its shared worker toast resolvers (X1t/JUt/vTe/GJ/r1t), separately from the feed rows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A banner's header shows Teams' account line in place of OST's name, checked side by side with Teams desktop
- [ ] #2 Reaction and mention banners carry Teams' avatar badge (the reaction glyph, the mention mark), and the photo is never drawn over by initials
- [ ] #3 Each activity type's banner headline and place line read as Teams' toast for it (replies in a thread, team and channel @mentions, chat reactions), checked side by side
- [ ] #4 Unit tests cover the toast wording per activity type
- [x] #5 Settled with a Teams re-check (the toast watcher started before each post, and OST Test 2's Channel settings › Notifications for OST Test Team read): whether Teams desktop 26334 banners an @person and an @team channel mention to OST Test 2 at all; OST banners them only if Teams does (2026-12-19: Teams showed none for either while OST showed both; until settled OST's banner behaviour for them is unchanged)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-19 14:42-14:50 UTC re-check (Teams 26334.1703.5459.7547, testpc2, OST Test 2): the whole screen pictured each second caught four Teams toasts, A like ("reacted to your message" / "Chat with OST Test 3", the like emoticon on the picture), B @person ("@mentioned you" / "OST Test Team > General", a red @ in a white circle), C @team ("@mentioned OST Test Team in General", a red team glyph), D reply ("replied in a thread", no badge). Teams reuses its toast window, which CDP doesn't list again, so the CDP watchers caught only A (the 11:00 miss). OST banners all four too: behaviour unchanged. OST Test Team's channels' notification setting (the service's, via OST): mentions for all; the Teams-UI read failed (the chats view was Combined then, see review-fix-queue 2026-12-19 14:33).
- Header and the like badge identical to Teams' (b0725m2 build). Added: C and D headlines from Teams' toastNotifications strings (k219fz4wt, k4169e21w, karcmegxi; Chat with: k7wywxy5), keyed in ids.json; the red @ (message-path @mention) and team glyph (@team activity) badges.
<!-- SECTION:NOTES:END -->
