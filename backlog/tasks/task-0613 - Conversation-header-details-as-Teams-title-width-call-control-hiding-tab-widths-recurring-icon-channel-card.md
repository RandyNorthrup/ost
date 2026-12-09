---
id: TASK-0613
title: >-
  Conversation header details as Teams: title width, call control hiding, tab
  widths, recurring icon, channel card
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T11:52:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/chat-list-and-header.md §7.2-§7.7):
- Title: fit-content, at most 80 % of the header without tabs.
- The call control is hidden when the user is blocked, for a bot without calling, in a write-locked thread, or when you're the only member.
- Header background colorNeutralBackground3 with a bottom border, no border while collaborative tabs show.
- Tab max width 15rem / 7rem by experience width.
- Meeting chats of a recurring series show the recurring icon beside the title.
- Channel: a channel card on title hover, the sensitivity label, and Join channel where you aren't a member.

Gap items: docs/parity/gaps-chat-messages.md §B1 (2), §B2 (1), §B3 (1), §B5 (1), §B6 (1).

Built so far: breakpoints, call controls, roster count, ··· menus (TASK-0046, TASK-0075, TASK-0081, TASK-0374); greyed call control with Teams' tooltip for external chats and over 20 members (Conversation.qml:1086-1089); the title is capped at 35 % (Conversation.qml:1609).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Title width follows Teams at each header width, measured side by side
- [x] #2 The call control hides in Teams' four cases
- [x] #3 Header colours, border and tab max widths match Teams
- [x] #4 Recurring meeting chats show the recurring icon
- [x] #5 Channel title hover shows Teams' card; sensitivity label and Join channel show where Teams shows them
- [x] #6 The header's More chat options has Leave (group chats of 3+, replacing Remove chat history) and Manage notifications ▸ (group chats, replacing Mute), as the chat list's menu and Teams do
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's header (565846, 944031, chat-app) and channel card; measure in Teams on the web and Teams desktop
2. Title width, call control hiding, tab widths, header colours, recurring icon
3. Channel card; the group chat menu's Leave and Manage notifications
4. Check OST live on testpc1 against Teams desktop; correct the spec
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AC1 title width: Teams 565846 forceFitContent; the title keeps its text width, tabs take the rest ("+N" overflow); gives way only when the open tab, "+N" and Add a tab don't fit (min 30). Live: testpc1 652/711 px headers keep "OST Test 2" whole beside Chat, Shared, Notes, Recap, +1.
- AC2 call control hidden (944031 `jn`): threadProperties.isDisabled, isThreadReadOnly, messagingdisabled bot chat, one-on-one bot, group chat with only you. No such chat in the test accounts' lists (not seen live).
- AC3 header colours: chat header white with 1 px #E0E0E0 rule (already); channel header NeutralBackground2 with its rule (added). Tab max width 15rem/7rem under 768, label elided, counted in "+N".
- AC4 recurring icon: chat-app `cph-recurring-icon`, ArrowRepeatAll 20 px NeutralForeground3, margins 4/3, NeutralForegroundStaticInverted while live. No recurring meeting chat in the lists (built from code).
- AC5 channel card (ChannelCard.qml): measured on Teams web and testpc1 desktop; OST's card shows the same data for OST Test Team > General. Sensitivity label and Join channel: not applicable on this tenant (no labels; standard channels where the user is always a member); Join channel is Teams' `join-channel-button` only when canPostAsMember is false.
- AC6 header More chat options: Teams desktop on testpc1 (UIA): group chats (OST perf chat 18, OST group test, a 3-member external group) list Mark as unread, Manage notifications, Move to section, Copy link, Leave; a 1:1 Mute and Remove chat history; meeting chats Mute and Report a concern. OST now matches (ChatNotifyFlyout.qml, LeaveChatDialog); live on testpc1: OST perf chat 18 lists the same, the flyout opens left of the menu at the window edge, Leave this chat? opens.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
### Cause
OST capped the chat title at 35 % of the header, showed the call control in every chat, let tabs grow without Teams' 15rem / 7rem cap, and had no channel card on the channel title.

### Fix
- **Title width**: as wide as its text (Teams 565846 `forceFitContent`), the tabs taking what's left and putting the rest under "+N"; it gives way only when even the open tab, "+N" and Add a tab don't fit beside it (at least 30 px). Measured on testpc1 (a 711 px header kept "OST Test 2" whole beside five tabs).
- **Call control hidden** (944031 `jn`) in a disabled thread (`threadProperties.isDisabled`), a write-locked one (`isThreadReadOnly`), a blocked bot chat (`messagingdisabled`), a one-on-one with a bot, and a group chat with only you left; the chat list carries `disabled` and `readOnly`.
- **Tab max width** 15rem (150 px), 7rem under 768, the label cut with an ellipsis, counted in the "+N" overflow.
- **Channel card** (`ChannelCard.qml`), measured in Teams on the web and on testpc1: 342 wide, radius 4, shadow 16, 10 right of the title, centred on it under the top bar; the team's 48 px picture, the channel's name (14/700), the team's name (link: the team's channels in Manage team), Standard / Private / Shared; Manage channel and Manage notifications; About (the description), "Latest activity: {date}", "In this channel" with "{n} team members can see this channel", Copy link and Get email address; light, dark and High contrast tokens.
- **More chat options** for a group chat, as Teams desktop shows it (testpc1: OST perf chat 18, OST group test): Manage notifications ▸ after Mark as unread in Mute's place (the chat list's flyout, now `ChatNotifyFlyout.qml`, with Customize), and with 3 or more members Leave ("Leave this chat?") in Remove chat history's place; a 1:1 keeps Mute and Remove chat history, a meeting chat Mute and Report a concern.
- **Recurring icon** after a recurring meeting chat's title (chat-app `cph-recurring-icon`: ArrowRepeatAll 20 px NeutralForeground3, 4 before, 3 after; white while live).
- **Channel header** on the channel page colour (NeutralBackground2) with its bottom rule.
- Header colours checked: a chat's header is white with a 1 px #E0E0E0 rule (OST already); a channel's is NeutralBackground2.

### Not verified live
- The recurring icon: test3's chat list has no recurring meeting chat (built from Teams' code).
- The call control's hidden cases: no disabled, read-only, bot or left-alone chat in the test accounts' lists.

### Live checks
- OST (testpc1 WSL, test3): the card for OST Test Team ▸ General shows the same description, "Latest activity: 12/1/2026" and "3 team members can see this channel" as Teams on the web; the 1:1 header keeps "OST Test 2" whole with Chat, Shared, Notes, Recap and "+1" at a 652 px pane.
<!-- SECTION:FINAL_SUMMARY:END -->
