---
id: TASK-1208
title: >-
  Drafts: a draft that didn't roam goes again once the connection is back, not
  only at its next change
status: To Do
assignee: []
created_date: '2026-12-26T11:07:00Z'
updated_date: '2026-12-26T11:09:00Z'
labels:
  - drafts
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A chat's draft roams to Teams' drafts service 400 ms after its box saves (OST's roam_draft). When that request fails (offline, a 5xx, a refusal, or the window's account not known yet), OST logs it and nothing more: the draft stays on this device and reaches the other devices only at its next change. A draft written on a train without network never reaches the phone.

How Teams 26334 does it (bundle read 2026-12-26; precompiled-shared-worker, modules 689783, 123974):
- A draft roams 60 s after the last edit (at most 120 s), or at once when the window loses focus or the compose closes (debounce 6e4, maxWait 12e4, flush on Blurred). The local save is 400 ms (composeDebounceDraftSyncDuration).
- Each request is retried at the HTTP level only: up to 4 tries with backoff from 1 s (at most 300 s); offline 2 tries 25 s apart; 502/503 up to 3; 401 once; 429 always; other 5xx yes; 403 never (maxRetryCount 4, maxRetryCountForOfflineResponse 2, retryIntervalForOffline 25e3). Then RoamMessageDraftWorkflow sets the draft's state to Error and stops: no outbox, nothing replays on reconnect, start or a timer. So Teams too sends such a draft only at its next edit.
- Drafts sync (syncDraftPrivateFeeds, last 7 days) at start, on the sync timer, and at once when the network comes back or the sign-in changes; pushes NewDraft/UpdateDraft/DeleteDraft; re-read on focus (enableDraftSyncOnFocus).
- Conflicts (routeDraftsConflicts): the same draft: the local copy wins when its edit time is newer or equal, else the higher version; a delete wins. Different drafts for one chat: both kept, the other one tagged Conflict, and the box offers "There's a draft saved from another platform" with Use this version / Discard (OST: resolve_draft_conflict). Tombstones last 24 h.

This task goes one step beyond Teams on purpose: a draft left unroamed goes again once the connection is back (Teams leaves it until the next edit).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A failed roam request is retried as Teams retries it: the counts and waits by status as in the description (403 never), each try asked again whose sign-in it has (TASK-1153's check)
- [ ] #2 A draft whose roam failed after the retries, or never went because the window's account wasn't known yet, is marked as not roamed and kept so across a restart
- [ ] #3 A draft marked not roamed goes again once the chat service answers again (the push socket's reconnect, or the next successful chat request) and at the next start's drafts sync, with its own account's sign-in only, at most once per reconnect, and not while drafts are sealed
- [ ] #4 Before it goes again, the drafts list is read: when the service has a newer version of the same draft, Teams' conflict rule decides (newer edit time or equal: ours; else the higher version; a delete wins); another draft for the same chat is kept and offered as Teams does (resolve_draft_conflict)
- [ ] #5 Nothing is sent twice: a resend of a draft that went meanwhile (an edit, the next change) becomes a PUT on its id, never a second POST
- [ ] #6 Tests: the retry table per status; offline then back (one resend); the account not known then known; another account signed in meanwhile (nothing goes); the conflict rows; a restart in between; a drill for each
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Coordinator, 2026-12-26: #4 comes before #3 in the code, so a resend never overwrites a newer version from another device. One test for an offline edit here while the phone made a newer edit meanwhile.

Open question (not a criterion yet): how many roam requests one message makes while someone types with pauses. OST saves the box 400 ms after the last change (Conversation.qml draftSave) and roams 400 ms after that save; a newer save supersedes the waiting roam. So every pause in typing longer than about 0.8 s sends one request. Teams sends one 60 s after the last edit, or at once when the window loses focus. No log with roaming on exists yet (it is off unless the tenant's ECS or OST_ROAM_DRAFTS=1 turns it on). Count requests per minute of typing from one such run with a test account first. If it is more than a handful, a longer wait plus 'at once on losing focus', as Teams does, becomes a criterion of its own.
<!-- SECTION:NOTES:END -->
