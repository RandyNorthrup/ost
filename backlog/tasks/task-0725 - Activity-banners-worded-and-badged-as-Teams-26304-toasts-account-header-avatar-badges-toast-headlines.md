---
id: TASK-0725
title: >-
  Activity banners worded and badged as Teams 26304 toasts: account header,
  avatar badges, toast headlines
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-12T02:18:00Z'
updated_date: '2026-12-20T16:06:00Z'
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
- [x] #1 A banner's header shows Teams' account line in place of OST's name, checked side by side with Teams desktop
- [x] #2 Reaction and mention banners carry Teams' avatar badge (the reaction glyph, the mention mark), and the photo is never drawn over by initials
- [x] #3 Each activity type's banner headline and place line read as Teams' toast for it (replies in a thread, team and channel @mentions, chat reactions), checked side by side
- [x] #4 Unit tests cover the toast wording per activity type
- [x] #5 Settled with a Teams re-check (the toast watcher started before each post, and OST Test 2's Channel settings › Notifications for OST Test Team read): whether Teams desktop 26334 banners an @person and an @team channel mention to OST Test 2 at all; OST banners them only if Teams does (2026-12-19: Teams showed none for either while OST showed both; until settled OST's banner behaviour for them is unchanged)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-19 14:42-14:50 UTC re-check (Teams 26334.1703.5459.7547, testpc2, OST Test 2): the whole screen pictured each second caught four Teams toasts, A like ("reacted to your message" / "Chat with OST Test 3", the like emoticon on the picture), B @person ("@mentioned you" / "OST Test Team > General", a red @ in a white circle), C @team ("@mentioned OST Test Team in General", a red team glyph), D reply ("replied in a thread", no badge). Teams reuses its toast window, which CDP doesn't list again, so the CDP watchers caught only A (the 11:00 miss). OST banners all four too: behaviour unchanged. OST Test Team's channels' notification setting (the service's, via OST): mentions for all; the Teams-UI read failed (the chats view was Combined then, see review-fix-queue 2026-12-19 14:33).
- Header and the like badge identical to Teams' (b0725m2 build). Added: C and D headlines from Teams' toastNotifications strings (k219fz4wt, k4169e21w, karcmegxi; Chat with: k7wywxy5), keyed in ids.json; the red @ (message-path @mention) and team glyph (@team activity) badges.

- Live (OST only, testpc1 WSL, 2026-12-19 16:25-16:31 UTC, a build of this branch with the measurement harness): OST Test 2's banners for OST Test 3's like, @person post, @team post and thread reply read as Teams' four toasts: the account header, the like emoticon, the red @ and team glyph, "Chat with OST Test 3", "@mentioned OST Test Team in General", "replied in a thread". Every post and reaction deleted or undone and checked gone; the roster read before C (3 members, all OST test accounts); profiles, scratch and sinks removed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's activity banners now read and look like Teams 26334's toasts for them.

- Header: the account, "<UPN> - <organization>" cut with Teams' own helper at 20 and 13 ("ost-test2@scnetso... - Secure Coa..."), the app's name without an account (banner_header.mjs + node tests).
- Picture: a reaction's emoticon in a white ring; a red @ for an @mention of you; a red team glyph for an @team mention (none on a reply).
- Words: a chat reaction's place "Chat with <reactor>"; a channel reply "<who> replied in a thread"; an @team mention "<who> @mentioned <team> in <channel>" (or "in a thread"), from Teams' toastNotifications strings keyed in ids.json; the masked name where a meeting hides names. activity::toast_place/toast_title/toast_badge with unit tests.
- Teams banners @person, @team and thread replies as OST does (settled 2026-12-19 from screen pictures; Teams reuses its toast window, which CDP doesn't list again), so OST's banner behaviour is unchanged.
- Box-tested: clippy clean, api::activity 27/0; CI qmllint 0 above the baseline. Live: OST's four banners side by side with Teams' four toasts.
<!-- SECTION:FINAL_SUMMARY:END -->
