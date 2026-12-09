---
id: TASK-0606
title: >-
  Starting and receiving calls as Teams: New chat calls, search dial, incoming
  toast context, Meeting started toast shortcuts, voicemail-merged missed calls
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-09T02:57:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/parity/calls.md §2-§6, §9; meetings.md §2; spec §13 L965): New chat lets you type names next to To and pick Video call or Audio call without sending a message; a call can start from search (and /call, federated calling where the tenant allows it). The incoming toast says which of your lines is called and whether the call is forwarded, delegated ("on behalf of"), from a call group, a call queue or your private line, and "Spam Likely". Ctrl+Shift+J joins from the Meeting started toast and Ctrl+Shift+R opens its chat. A missed call with a voicemail shows as one entry (MC1485056).
Gap items: docs/parity/gaps-calls-meetings.md §15 (5 items: calls from New chat/search, incoming toast context, Meeting started shortcuts, missed call + voicemail, /call and federated).
Built so far: chat header Video/Audio call and Alt+Shift+V/A (Conversation.qml:2044-2056, Main.qml:533-534), profile and hover card calls (ProfileCard.qml:177, HoverCard.qml:136), Meeting started banner (NotificationBanners.qml:627), incoming toast (NotificationBanners.qml:829), voicemail kind in Activity (ActivityView.qml:319); TASK-0046, TASK-0367.

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 New chat with names in To offers Video call and Audio call as Teams desktop does, and calling from there starts the call without a message, checked side by side
- [ ] #2 Calling from search works where Teams offers it
- [ ] #3 The incoming toast shows forwarded / delegated / call group / call queue / private line context and Spam Likely from the invitation's fields
- [ ] #4 Ctrl+Shift+J and Ctrl+Shift+R act on the Meeting started toast
- [ ] #5 A missed call with a voicemail is one Activity/History entry, as Teams shows it
- [ ] #6 Federated calls and /call behave as Teams desktop does (built or recorded as absent in Teams)
- [ ] #7 The Meeting started toast bypasses Do not disturb as Teams' does (OST drops it today: notify_meeting_start passes urgent=false to toast_decision)
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the confirmation: a group chat's Audio call rings everyone at once (Conversation.qml:2211, Main.qml:4952); the call-waiting beep every 5 s (desktop/src/call_waiting.rs:231-260)
<!-- AC:END -->
