---
id: TASK-0607
title: >-
  Your own presence as Teams: priority contacts through Do not disturb, pushed
  own presence, app-set states, status-change alerts, flyout picture
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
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
Teams' toast rule (docs/spec/presence.md "Do not disturb and notifications"): a chat toast's isUrgent = isFromPriorityContact || isUrgent; isFromPriorityContact is a 1:1 chat (or activity type UserContact / Mention / Reaction) whose sender is in the priority-contacts list (enablePriorityContactsNotifications), so priority contacts break through DND and Presenting (redacted while presenting). Teams follows your own presence through presenceUpdateEvent, not a poll, and shows app-set states on you: In a call / In a meeting / Presenting, Out of office (purple), Focusing, Away with Last seen (docs/parity/shell-settings.md §3.2, §3.7). Outside calls you can only pick a status less available than the computed one (SS §3.3, order Available > Busy > In a meeting > In a call > DND > BRB > Away > Offline). Notify when available raises a banner and feed item when a tagged person (up to 15) becomes available (SS §3.5). Clicking the avatar in the profile flyout changes your picture (SS §2 header).
Gap items: docs/parity/gaps-shell-calendar-files.md §4 (1 item), §5 (5 items).
Built so far: toast_decision drops banners under DND/Presenting and lets urgent ones through (desktop/src/backend.rs:6051, TASK-0041); Privacy ▸ Manage priority access edits the list (TASK-0088, SettingsView.qml:2225, api::contacts PeopleList::Priority); own presence comes from the minute presence poll through the self chat entry (Main.qml:1959-1961, desktop/src/presence_watch.rs); Presence.activityLabel words call activities on cards (Presence.qml:43); Notify when available tagging (TASK-0075, contactsv3) and Settings ▸ Notifications ▸ Presence ▸ Manage status notifications (TASK-0088); View account in the flyout (TitleBar.qml:1308); ProfilePictureDialog.qml exists for personal accounts only.

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A 1:1 message from a priority-access contact shows a banner while you are Do not disturb (redacted while presenting), exactly as Teams desktop shows it, checked live with two test accounts
- [ ] #2 Your status in the title bar and flyout follows the presence service's pushed updates (no 60 s lag) and never falls back to Available when the self chat is missing
- [ ] #3 Your own flyout and title bar show In a call, In a meeting, Presenting, Out of office and Focusing with Teams' labels and colours, checked side by side with Teams on winpc
- [ ] #4 Outside calls the status menu only lets you pick a status less available than the computed one, as Teams does
- [ ] #5 When a person you tagged with Notify when available becomes available, OST shows Teams' banner and feed item
- [ ] #6 Clicking the avatar in a work account's profile flyout opens Teams' change-picture flow and the new picture shows in Teams
- [ ] #7 Unit tests cover the priority-contact toast rule and the status ordering rule
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: your own Out of office presence isn't shown in your flyout and title bar (TitleBar.qml:1208)
- [ ] #9 Status Duration offers Custom with Teams' Expiration date and time pickers after the presets
<!-- AC:END -->
