---
id: TASK-0405
title: >-
  Quick views and messages as Teams: Mentions rows and unread state, row dates,
  Saved pictures, message menu order, group read receipts
status: Done
assignee:
  - '@t405'
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-12-01T04:46:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).

Built so far: MentionsView.qml (sender rows, filters, keyboard), QuickListView.qml (Followed threads and Saved in Teams' row layout with the chat picture and 'Sender: text'), Saved / Remind me / Ask Copilot in the message menu (TASK-0363, 0373; MessageHost.qml, order measured on Teams on the web), read receipts (Conversation.qml statusIcon, api::messages::apply_seen).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 C-12: The Mentions quick view shows Teams' rows (chat name with its picture, the sender's picture and 'Sender: text' over two lines, Save and ··· on the row), Teams' items and unread state (dot, bold, the Mentions row's count) and its empty-pane illustration, checked side by side
- [x] #2 C-13: Quick view rows (Mentions, Followed threads) date anything before today as Teams does (month/day), checked side by side
- [x] #3 C-14: Saved rows for group chats show the chat's merged picture, as the chat list and Teams do, checked side by side
- [x] #4 C-15: A message's and a post's ··· menu list Share to Outlook before Mark as unread, as Teams desktop does, checked side by side
- [x] #5 C-16: A group chat's read receipt on your newest message (Sent / Seen by everyone) matches Teams' for the same message, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams (bundles from testpc2's Teams 26304, Teams web over my own headless Chrome as ost-test1, chat service data): Mentions slice source/rows/read state, slice times, card pictures, menu usage sort, Seen rule.
2. C-16: Seen only when every other current member has a horizon (members from the chat service); Read by N of M counts members.
3. C-15: secondary items sorted by the apps usage appActions (middle tier), picks recorded there.
4. C-12: Mentions from 48:mentions (isread/issaved), Teams' message-slice-card rows, mark read on pick (+ Activity record), More options, deleted-team mentions left out, Teams' picture.
5. C-13/C-14: Theme.sliceStamp for quick view times; Saved/Followed cards with the chat's merged picture, 1:1 layout, times, 12 px row offset fixed.
6. Unit tests, --quick-views-check harness, spec, live side by side with Teams desktop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (2026-11-30):
- C-16: Release planning has 3 members but only 2 consumption horizons (the third member publishes none: read receipts off). Teams 298781 `a` returns nothing when the other horizons don't match the other members ("consumption horizons mismatch with members"), so Teams shows Sent; OST computed over the horizons present and said Seen by everyone.
- C-15: the secondary items are sorted by the apps usage appActions (middle tier beta/users/apps/usage, an LRU Teams writes on every menu click). ost-test1's list starts with share-to-outlook, so Teams desktop showed Share to Outlook first; OST Test 2 (no such use) keeps Mark as unread first. Not a desktop/web difference.
- C-12: Teams' Mentions slice reads 48:mentions (records with isread/issaved), not the Activity feed. A record is unread until isread is "true". Opening the view marks nothing read (Teams web, ost-test1); picking a row PUTs isread "true" on the 48:mentions record and the matching 48:notifications record; Mark as unread PUTs "false" on both. Two records from a deleted team's channels are in the stream but not in the view.
- C-13: BaseSliceItemModel.formatTimestamp: today's time, month/day this year, month/day/yy before.
- Rows are one shared message-slice-card (Mentions, Saved, Followed threads): list 101 down, first card 2 under; OST's quick view rows were 12 px high.

Live (2026-11-30, OST harness build on linuxlt as ost-test1, 1280x680, --quick-views-check [--quick-views-write]: 0 failures):
- Mentions side by side with Teams web (my own headless Chrome as ost-test1, same client): same rows, order, places, pictures, unread dots/bold, 12:20 AM / 11/25 / 11/5 times, first row's Save and ··· , count 2 on the Mentions row; deleted-team mentions gone. Teams desktop on winpc showed the Mentions row bold with its count for a new mention.
- Picking a mention in OST: chat opens, 48:mentions record read (read back), count down; Mark as unread puts it back.
- Saved: Release planning with its merged picture (as Teams desktop's audit shot) and 11/25.
- Followed threads: 11/26, 11/25, 11/17… (no weekdays).
- Release planning: newest own message Sent (circle check), as Teams desktop.
- OST Test 2 chat, received message ···: Forward, Copy link, Save this message, Remind me, Pin for everyone, Ask Copilot | Share to Outlook, Mark as unread, Translation | Report this message | More actions, as Teams desktop (ost-test1's usage starts with share-to-outlook).
Not verified on desktop: whether merely opening Mentions marks anything read (winpc and testpc1 Teams were in use by other agents); on Teams web it doesn't.

Review fixes (Codex on PR #127): no Seen without a usable horizon; a mention's read request always carries its Activity record; a newer deletion record keeps older copies of a mention out. A 1:1 chat's members come from its id (no extra request). Re-checked live on the rebased build: --quick-views-check --quick-views-write 48 ok, 0 failures; after Mark as unread both the 48:mentions and the 48:notifications record read "false".

Codex round 2-3: Activity-backed mention rows (personal accounts, before 48:mentions is read) offer no Save or Mark as unread; an Activity mention marked read (opened in Activity, or Mark all as read item by item) now marks its 48:mentions record read too (Teams' toggleActivityRead fan-out). Live: --quick-views-check --quick-views-write 53 ok, 0 failures, including the Activity-to-Mentions read.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Quick views and message menus as Teams (audit C-12..C-16).

- C-12 Mentions: rows come from 48:mentions (Teams' Activities_Mentions slice) with each record's own read and saved state; Teams' message-slice-card rows (the place's picture, place, time, the 1:1 / group layouts, unread dot and bold, Save and More options on hover and on the focused row); picking marks the record and its Activity record read; More options: Mark as read/unread, Go to conversation; mentions from conversations Teams doesn't know are left out; Teams' Mentions picture.
- C-13: quick view times are Teams' slice times (today's time, else month/day, month/day/yy before this year).
- C-14: Saved/Followed rows show a group chat's merged picture and a 1:1 chat's person; Saved rows show their time; the cards sit where Teams' do (12 px lower than before).
- C-15: the message menus sort their secondary items by your usage (the apps usage appActions Teams keeps on the middle tier) and record OST's picks there, so Share to Outlook comes first for ost-test1 as in Teams.
- C-16: Seen / Seen by everyone only when every other member has a read horizon; Read by N of M counts the chat's members.

Tests: Rust unit tests (seen rule, readers, mentions parsing, usage LRU); --quick-views-check harness (0 failures live); specs updated.
<!-- SECTION:FINAL_SUMMARY:END -->
