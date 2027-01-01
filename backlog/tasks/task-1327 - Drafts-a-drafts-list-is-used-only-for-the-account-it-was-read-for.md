---
id: TASK-1327
title: 'Drafts: a drafts list is used only for the account it was read for'
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T17:26:00Z'
updated_date: '2026-12-28T08:40:00Z'
labels:
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Opening a chat reads the chat service's drafts list, for its scheduled messages and, where drafts roam, for other devices' drafts. load_scheduled_for used the answer without asking whose it is. When you signed out and another account signed in while the read was on its way, the former account's drafts were taken into the new account's view and saved in its drafts file. sync_roamed_drafts asks before the request and again before it takes the list in (draft_roams_as, TASK-1153).

Fixed for released versions in 0.6.12.

A sent message that comes back as a draft, from a list read before its delete went, is another fault with a task of its own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 load_scheduled_for uses a list only when the account it was read for is still the one signed in, asked before anything is done with it and again before the translated rows show
- [x] #2 What is kept on this device (apply_roamed, return_gone_scheduled_edits, forget_cancelled, resume_cancels) also needs the drafts not sealed; rows that are only shown don't
- [x] #3 Every other reader of the list that takes it into the view or a file asks the same
- [x] #4 Each part has a test that is red without it
- [x] #5 A chat opened before the window knows its own account (from the list kept from the last run) still shows its scheduled messages
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One function that asks the sign-in stored now whose a drafts list is, by the account its request was made with.
2. load_scheduled_for asks it before the first use of the list and again before the translated rows show; what is kept on this device also needs the drafts not sealed. sync_roamed_drafts uses the same function.
3. Tests with a stand-in chat service: another account signed in meanwhile, nobody signed in, a chat opened before the window knows its account, a personal account whose Skype ID comes late; a red drill for each part.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
drafts_list_still_ours asks the sign-in stored now for the account the list was read for, on the Qt thread, right before each use. That account is the request's own, not the window's: the window doesn't know its account before the overview has loaded, and a chat from the kept list can be open before that. Its drafts are sealed then, so only its scheduled messages show, and what is kept on this device is left for the next list.

Checked in a cloud run (2026-12-28, on main e9c73340dd): the format check, both Clippy runs and every test of ost-desktop (1758) pass; backend_chat_roam_account_tests.rs has four new ones. Six drills, each red only where predicted: whose list it is not asked (1 test), asked only once the window knows its account (3), the two account ids compared as text (1), not asked again before the translated rows (1), the kept lists touched while the drafts are sealed (1), the drafts sync not asking again (1).

Not seen live: it takes a sign-out and another sign-in within one request, and drafts don't roam on our tenant.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A chat's drafts and scheduled messages, read for one account, are no longer used once another account has signed in, or nobody is: the scheduled messages' reader asks before it uses the list and again before it shows the translated rows, by the request's own account. A chat opened before the window knows its account still shows its scheduled messages. 0.6.12 has the fix for released versions.
<!-- SECTION:FINAL_SUMMARY:END -->
