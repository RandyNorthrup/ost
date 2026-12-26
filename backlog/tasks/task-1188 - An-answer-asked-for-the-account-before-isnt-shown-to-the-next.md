---
id: TASK-1188
title: An answer asked for the account before isn't shown to the next
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-26T03:19:00Z'
updated_date: '2026-12-26T10:03:00Z'
labels:
  - accounts
  - start
dependencies:
  - TASK-0909
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-1153 another account's sign-in restarts OST, so within one process an account's views go only at a refused sign-in or at sign-out: the sign-in page comes, then either the same account's load or the restart. A read asked before that can come back after it: Quick views (Mentions, Saved, Followed and the others) take the answer of channel_action whatever happened since, so an answer still on its way shows the account's rows again behind the sign-in page, or after the same account signs in again before its own read. The raw answers the views keep for the identity masking (channel_result_raw, and Find in chat's and the search page's ones to be checked) aren't emptied with the views either, and a masking change publishes them again. Nothing asked for or kept before a refused sign-in or sign-out is published after it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One account counter in the backend, raised where an account's views go at a refused sign-in or at sign-out (another account's load restarts OST since TASK-1153); channel_action takes it at the call and drops its answer when it has moved on
- [ ] #2 Every other read that publishes names or texts goes through the same check; the task's notes list them (by qt.queue with a set_*_json or *_result), each as guarded, harmless or already checked
- [ ] #3 The kept raw answers and the shown properties are emptied together with the views
- [ ] #4 Tests: an answer that comes after a refused sign-in or sign-out publishes nothing, one before it does, and a masking change after it publishes nothing of what was kept; each red without its line
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One account counter (account_turn.rs): raised first thing where the views go (forget_shown_account: sign-out, refused sign-in, another account's load); a ForAccount handle takes it with the Qt thread at the call and drops an answer queued after it moved on.
2. channel_action takes ForAccount; then every other read's qt_thread() that publishes names or texts, each listed in a source test as guarded, harmless or already checked (a new one must be listed).
3. channel_result_raw, Find in chat's and the search page's kept raw answers and their shown properties emptied with the views.
4. Tests: before/after answers, a masking change after the turn; drills for each.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the account-change sweep on TASK-0909's #976 (2026-12-26, all QML files with typed text, read one by one):
- Feeds the account change doesn't empty (forget_shown_account empties only the chats, messages, current chat, Activity and thread windows): teams, folders, communities, reminders, contacts, people, new-chat people, a chat's members, custom emoji, fun results, the search page, search suggestions, settings, the profile card, the app store's, and the calendar, calls and files backends.
- Main-window views that show rows from them after the change, until their next read: the chat list's teams and channels tree, folders, communities, reminders and followed threads (and its typed filter); the title bar's search text, pills, suggestions, top people and history; Search (query, filters, preview, results); Settings (with the out-of-office texts and copied people lists); Your teams and Join a team; Manage team and Manage channel with their members, pending requests and tags (reset only when a chat was open, by the current chat changing); the Store and Manage apps; the app bar's entries; People (work and personal); Calls with its dial pane and priority contacts; Meet; Meeting recaps; Events; OneDrive with its details and preview; Downloads; Discover; every main-window app page (loaded as the account before).
- The masking's forget at the change doesn't move maskingGeneration, so what reacts to it (Meeting recaps, the popups that close on masking) doesn't.
- Unsure: Find in chat's From list while its pane is hidden; a security key's PIN prompt in a main-window app page.
Another account signing in sees none of this once OST restarts for it; until then, and behind a refused sign-in's page, these are the account before's, and any answer still on its way fills them again.

Things that go on by themselves after an account change (checked 2026-12-26; the work location dialog and the Files tab's upload queue were fixed with #976):
- Main.qml saveAsDialog (a native dialog the popup closer doesn't reach): its queued requests and an answer given after the change run FilesBackend's pending_saves (a drive, file or clip download) with the next account's sign-in, into the folder picked. pending_saves and the QML queue aren't emptied at the change. Fix: empty both at accountGone (a later answer then finds nothing, save_as_answer returns).
- DiscoverView.pendingPrefs: the answer to the head after the change sends the next queued Discover preference (hide or show an author or channel) with the next account's sign-in. Fix: empty it at accountGone (a later answer then finds no head).
- WebApp.pendingPermissions: a page's permission request waiting for the app's facts is decided by the next account's facts, and granted to the page the account before loaded, if that page still lives. Fix: deny them at accountGone.
- ChatBackend's attach_uploads, keyed by chat and path only: an upload the account before started finishes with its sign-in, and its record (a link to its OneDrive file) stays. The next account attaching the same file in the same chat (a group chat both are in) gets that record and sends it. Fix: empty the store at the change, or key it by account too.
- CloudAttach.pending: no gap found. Its cards are kept per chat when the box leaves the chat and KeptBoxes forgets them all when the account changes; a read answered after finds no card (placeOf is null). Conversation, NewChat and PostThread pendingFiles likewise: the box's files go with KeptBoxes, NewChat and PostThread's windows close at accountGone; what stays is the backend's attach_uploads above.

Cut down (coordinator, 2026-12-26): since TASK-1153 another account's sign-in restarts OST, so #1-#4 hold for the refused sign-in and sign-out window alone. The former #5 (a finished attach upload of the account before reused by the next one) doesn't arise any more: the finished uploads are kept in memory and go with the process at the restart, and the same account signing in again after a refusal may reuse its own.
<!-- SECTION:NOTES:END -->
