---
id: TASK-0389
title: >-
  Personal accounts: chat requests, Teams free pictures and the link pre-join's
  account card, as Teams
status: To Do
assignee: []
created_date: '2026-11-29T19:40:00Z'
updated_date: '2026-11-29T19:56:00Z'
labels:
  - personal-accounts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0287 AC #2 on Teams desktop 26304 (testpc2, OST Personal 2's window) next to OST signed in as OST Personal 1 (2026-11-29; screenshots ~/.local/share/ost-remaining/personal/ac2p-*).

Built so far: Teams free's request view, Requests row and pane, Accept/Block (TASK-0293), the People app with its empty views (TASK-0295), the pre-join for Teams free meeting links (TASK-0298/0369; title, no Room audio and the link click from a chat fixed in TASK-0287's PR).

Differences left:
- A 1:1 that turns into a request (the other person deleted you as a contact, then you write) stays in Teams free's Chats list in bold with 'New message' in place of the text, besides the Requests row; OST lists requests only under Requests (ChatList.qml hides c.request for personal accounts). Check whether a brand-new request is listed in Chats too before changing it.
- Teams desktop (944 px window) opens the Requests pane in place of the chat list, with a back arrow; OST shows it as a column beside the chat list. Check at wider windows.
- Teams free draws its own 3D pictures: the request view (chat bubbles), the Requests pane's 'Select a chat request item to accept or block.' and People's 'Bring your contacts with you'; OST uses work Teams' pictures (chat-request.svg) or an icon.
- The pre-join opened from a teams.live.com/meet link has an account card at the top (name, email, Change: 'Change account or org' with the signed-in accounts, Add another account, Join without signing in); OST's has none.
- OST Personal 1 can't start a 1:1 with any work user: Teams free's groups service answers POST /v1/threads with 403 {message: 'ChatService request failed'} (the same request worked for OST Personal 2 on 2026-11-27). See what Teams free shows for it (web as Personal 1) and show that in OST instead of the raw HTTP error.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A chat that becomes a request is listed as Teams free lists it
- [ ] #2 The request view, Requests pane and People empty views use Teams free's pictures
- [ ] #3 The pre-join for a Teams free link shows Teams' account card with Change
- [ ] #4 A refused new chat shows Teams free's message, not the HTTP error
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Also seen: OST's link preview card in a sent message reaches past the bubble's right edge (Teams fits it inside), and in the notes chat the card appeared only after the chat was reopened (in a 1:1 it showed at once).
<!-- SECTION:NOTES:END -->
