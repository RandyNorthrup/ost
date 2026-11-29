---
id: TASK-0389
title: >-
  Personal accounts: chat requests, Teams free pictures and the link pre-join's
  account card, as Teams
status: Done
assignee:
  - '@tperQ'
created_date: '2026-11-29T19:40:00Z'
updated_date: '2026-11-29T22:35:00Z'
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
- [x] #1 A chat that becomes a request is listed as Teams free lists it
- [x] #2 The request view, Requests pane and People empty views use Teams free's pictures
- [x] #3 The pre-join for a Teams free link shows Teams' account card with Change
- [x] #4 A refused new chat shows Teams free's message, not the HTTP error
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research on Teams 26304 (testpc2, Personal 2's window) and teams.live.com (Personal 1, own headless Chrome): request listing, Requests pane width, pictures, link pre-join card, the 403.
2. Chat list: list a request in Chats the way Teams' worker does; Requests pane in the list's place in a narrow window.
3. Teams free's 3D pictures (request view, Requests pane, People empty views).
4. Pre-join from a teams.live.com link: account card with Change.
5. Refused new chat (groups service 403): Teams free's 'Failed to send.' with Retry and Delete.
6. Preview card fits its bubble.
7. Harness build, live check OST as Personal 1 (testpc2 WSL) beside Teams desktop and web.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (2026-11-29, Teams 26304 on testpc2 as OST Personal 2, teams.live.com as OST Personal 1 in a headless Chrome on linuxlt; docs/research/personal-accounts-features.md item 9):
- Which requests Chats lists: Teams' worker (recentsChats, excludeChatRequests) leaves requests (relationshipState.inQuarantine) out of Chats unless the chat's interopconversationstatus is Accepted, which Teams writes only to its own store when you press Accept. So a 1:1 you had accepted in that client stays in Chats with 'New message' when it becomes a request again (desktop, both times), and a request never accepted there is under Requests only (teams.live.com after a reload; OST with a fresh profile). A brand-new request has never been accepted, so it is Requests only.
- Requests pane: in the chat list's place with a back arrow at 960, 980 and 1000 px; beside the list from 1024 px (Personal 2's window resized). The row border seen on 2026-11-29 was the keyboard focus, not a card.
- Pictures: request view chat bubbles (256), Requests pane picture (192) from Teams' hashed assets; People's person-toggle-on / person-hint (192) from evergreen assets; light and dark.
- 403: account-side. teams.live.com as Personal 1 gets the same 403 'ChatService request failed' to its own POST /api/groups/v1/threads with OST Test 3 and shows the message as 'Failed to send.' (red bubble, Retry, Delete) in the new conversation.
Built: requestListed (remembered Accept, state file chat-requests.json) lists such a request in Chats with 'New message'; Requests pane in place below 1024 px with a back arrow; Teams free's pictures in the request view, Requests pane and People empty views; the link pre-join's account card with Change ('Change account or org', the accounts that can join, Add another account); a refused new chat (api::ChatRefused) keeps the form with the person's header, Now chatting with, the time and the message under 'Failed to send.' with Retry and Delete; the preview card narrows to its bubble; a send-time preview shows at once (notes chat); an empty People reply no longer reads as an error; answered requests are forgotten once the list catches up, so a chat can become a request again.
Not offered: 'Join without signing in' (OST has no anonymous join) and work accounts in Change account (OST joins a Teams free meeting only with the personal account).

Live (testpc2, harness build of this branch, OST signed in as OST Personal 2 in its own config folder, beside Teams 26304's Personal 2 window): the request listed in Chats after an Accept made in OST and under Requests only with a fresh profile, as Teams; the Requests pane in place at 960 px with the back arrow and beside at 1400; the request view, Requests pane and People pictures; the pre-join from a teams.live.com/meet link with the account card and Change account or org; the refused new chat's form (shown through the harness, as backend.newChatRefused leaves it); a link card inside its bubble and on a notes-chat message at once. Not live in OST: the groups service's 403 itself, which only OST Personal 1 gets; Microsoft wouldn't send Personal 1 a sign-in code any more on 2026-11-29 ('We couldn't send the code', after three codes that day) and the tpercp1 profile's tokens on linuxlt had expired. The 403 and Teams free's message for it were checked on teams.live.com as Personal 1; ChatRefused is unit-tested.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chat requests are listed as Teams free lists them (Chats too only for a chat you had accepted, kept like Teams' own interopconversationstatus), the Requests pane takes the list's place below 1024 px, Teams free's 3D pictures are used for requests and People's empty views, the link pre-join has the account card with Change, a refused new chat shows 'Failed to send.' with Retry and Delete, and link preview cards fit their bubble and show at once in a notes chat. The Personal 1 403 is account-side (teams.live.com gets it too).
<!-- SECTION:FINAL_SUMMARY:END -->
