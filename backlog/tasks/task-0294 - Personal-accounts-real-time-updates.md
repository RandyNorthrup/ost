---
id: TASK-0294
title: 'Personal accounts: real-time updates'
status: Done
assignee:
  - '@tperH'
created_date: '2026-11-25T15:26:00Z'
updated_date: '2026-11-29T16:49:00Z'
labels:
  - personal-accounts
dependencies:
  - TASK-0293
references:
  - docs/research/personal-accounts-features.md
  - docs/research/personal-accounts-protocol.md
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Messages, typing, read receipts and calls arrive for work accounts over Trouter. Personal accounts use the consumer Trouter and registrar (TFL registration); one source says chat messages don't arrive by push there and polls instead.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 New messages, typing and read receipts appear within seconds for a personal account
- [x] #2 If push doesn't deliver chat messages, OST polls like Teams' web client does, without extra load when idle
- [x] #3 Incoming calls and notification banners work for a personal account
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Personal accounts negotiate at the Skype Trouter (go.trouter.skype.com v4/a takes the consumer Skype token) and register at Teams free's registrar (edge.skype.com v2) with TeamsCDLWebWorker_2.7/TFL (ttl 3600) and <epid>_GG 2.3, re-registering before the ttl; no Better Together.
2. Chat pushes (NewMessage, typing, read receipts) flow through the existing data-frame parsing into event_hub, so the desktop reacts as for work accounts.
3. Calling registration (TFLSkypeSpacesWeb on the Teams Trouter) for incoming calls: check what is needed; calls are TASK-0299.
4. Live: OST Personal 1 in OST on linuxlt, messages/typing from OST Personal 2 via the chat service.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-11-28 (tperA) Built: a personal account negotiates at the Skype Trouter (go.trouter.skype.com v4/a takes the consumer Skype token: pub-csm socket, edge.skype.com registrar) and registers its socket at Teams free's registrar https://edge.skype.com/registrar/prod/v2/registrations as the web client does (TeamsCDLWebWorker_2.7, productContext TFL, ttl 3600; <epid>_GG TeamsCDLWebWorker_2.3, ttl 86523; X-MS-Migration: True), re-registering before the ttl. No Better Together and no message_loss 1.9 re-registration for personal accounts. Web client's own handshake (check + /v4/c + user.authenticate) is in protocol doc §9.3.
- Live on linuxlt (OST Personal 1 in OST, profile tperAp1; OST Personal 2 sending through the chat service): both registrations succeeded, Trouter connected; Control/Typing and NewMessage pushes reached the socket within a second (OST_TROUTER_DUMP_DIR frames), and OST showed its notification banner for the message ("OST Personal 2: OST TASK-0294 banner check"; the chat's name is "Unknown" until TASK-0293 resolves personal chats' members). Chat messages do arrive by push, so no polling fallback is needed (AC #2).
- Not verified: read receipts. A consumption horizon PUT by OST Personal 2 gave no push, and the consumer chat service's /threads/{id}/consumptionhorizons answered an empty list; how Teams free shows Seen needs a capture with both accounts (TASK-0293's chat view).
- Not built: incoming calls. Teams free rings over a second socket on go.trouter.teams.microsoft.com registered as SkypeSpacesWeb / TFLSkypeSpacesWeb_2.0 at teams.microsoft.com/registrar/prod/v2 (captured, §9.3); answering needs the consumer calling stack (flightproxy cpconv), which is TASK-0299. Moved there as an AC.

Built so far: push connects for personal accounts (Skype Trouter negotiate at go.trouter.skype.com) and registers at Teams free's registrar (TeamsCDLWebWorker_2.7/TFL + <epid>_GG 2.3, renewed before the 3600 s ttl); new-message and typing pushes verified live within a second, with OST's notification banner; no polling fallback needed (AC #2). Left: read receipts are unverified (no push seen for a read horizon; the consumer consumptionhorizons list was empty); incoming calls need Teams free's calling socket (captured in protocol doc §9.3) and the consumer calling stack, TASK-0299.

- 2026-11-29 (tperH) Research (teams.live.com, two headless Chrome profiles on linuxlt, capture in protocol doc §14): read receipts DO arrive by push: when the other person reads, your chat socket gets a NewMessage with messagetype ThreadActivity/MemberConsumptionHorizonUpdate (from the thread itself, content = their horizon); Teams free then reads /threads/{id}/consumptionhorizons (both members listed; tperA's empty list isn't reproduced) and shows Seen. Teams free has no 48:notifications: Activity is a thread of its own (19:stream01_…, threadType streamofnotifications) made with the first activity, read as {chatsvc}/v1/users/ME/streams/notifications/messages; item wording 'X reacted to your message' / 'Chat with <short name>'.
- Built: horizon-update pushes no longer mark a chat unread (OST counted them as new messages from someone else; the open chat still reloads its Seen marks); a personal account's Activity reads the streams/notifications feed, learns the stream thread from it or from the push that makes it, refreshes on its pushes, keeps it out of the chat handling, and marks items/feed read on that thread; 'Chat with %1' for personal chat activities; --realtime-test harness (REALTIME lines: newest messages, Seen, typing, unread chats, Activity, call state, banners).
- Live (linuxlt, build 4443f78e, OST Personal 1 in an isolated config; OST Personal 2 and Personal 1's own web client in headless Chrome): own message sent from the web client appeared in OST in 3 s; Personal 2 opened the chat → OST showed Seen 4 s later; Personal 2 typing → 'OST Personal 2 is typing' in 2 s; reply in 3 s; a message in the group 'OST and OST Test 3' → banner (title the group, 'OST: …', quick reply) in 1 s and the chat unread; a like → Activity 'OST Personal 2 reacted to your message | OST TEST 294 live seen check | Chat with OST', badge 3, in 2 s; Personal 2 called → OST ringing (call card) in 5 s, hung up → ended and 'Missed call from OST Personal 2' in Activity; Personal 2 reading Personal 1's group message → horizon push, the group stayed read. Mic: no OST stream on alsa_input (watcher log empty).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Personal accounts get real-time updates as Teams free does them.

- Push: the Skype Trouter chat socket (TASK-0294 earlier work) and the calling socket (PR #84) deliver messages, typing, read receipts, reactions, Activity and incoming calls.
- Read receipts: Teams free pushes ThreadActivity/MemberConsumptionHorizonUpdate; OST reloads the open chat's Seen marks and no longer counts it as an unread message (also for work accounts).
- Activity: a personal account's feed is its streams/notifications thread (19:stream01_…, streamofnotifications), read, refreshed on push and marked read there; personal chat activities read 'Chat with <name>'.
- Banners: message banners and the incoming call card verified for a personal account.
- --realtime-test harness for live checks. Research in docs/research/personal-accounts-protocol.md §14.

Live on linuxlt with OST Personal 1/2: Seen 4 s after the other person opened the chat, typing 2 s, messages 3 s, group banner 1 s, Activity 2 s, ringing 5 s and the missed call after hang-up. Tests: event_hub read-receipt and stream tests, activity personal feed test.

Not verified: reaction banners (OST shows none for work accounts either; Teams free's setting says 'Show in Activity and banner'), Activity's mark-as-read on the personal thread from the UI (code path shared with work, endpoint seen in the capture).
<!-- SECTION:FINAL_SUMMARY:END -->
