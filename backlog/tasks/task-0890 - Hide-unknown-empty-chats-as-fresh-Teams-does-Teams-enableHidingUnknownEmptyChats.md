---
id: TASK-0890
title: Don't list chats with no last message, as Teams' chat list rule does
status: To Do
assignee: []
created_date: '2026-12-18T22:17:00Z'
updated_date: '2026-12-18T23:01:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured in TASK-0707's live run (2026-12-18 22:00-22:14 UTC, OST Test 2; OST main d715e6966, Teams desktop 26304 on testpc2, Teams web in a fresh Chrome profile on linuxlt). Fresh Teams (empty local store) does not list 9 empty group chats that Teams desktop lists bold from its own history (6 of the 'OST and OST Test 3' chats, the 805 chat, OST TEST 350 copy, OST meet now check 3); OST lists them, as read.

Teams' rule, read in Teams 26334.1703.5459.7547's own bundles on testpc2 (desktop-assets/hashed-assets, precompiled-web-worker-inner~0 and precompiled-shared-worker; 2026-12-18): its chat list's support check lists a chat only if y(e,t) = !isEmpty(e.lastMessage) || Sd(e.id) || I_(e) || t, else 'Item does not have a last message defined or is empty'. The chat service lists those 9 with lastMessage {} (isemptyconversation 'True'), so fresh Teams leaves them out; Teams desktop keeps their AddMember from the push it got as each was made, so it lists them. (enableHidingUnknownEmptyChats, 'Item is a CSV1 empty chat to hide', applies only to consumer one-on-ones, ids ending '@oneToOne.skype', so it is not the rule here.)

OST lists 'chats nothing has been said in' (api::chat's unlisted leaves out only empty one-on-ones). With Teams' rule, a chat whose last message is still empty after quiet_chats fills in what OST learned (by push, or the CSA delta after the kept token) is not listed, until a message comes. TASK-0707's AC #3 (the Chats badge, OST 29 against fresh Teams' 27) may come from the same listing difference: the counted chats' ids from --chat-badge-check name the two.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 --chat-badge-check logs the id and section of every chat a section's badge counts, so a count can be compared with Teams chat by chat
- [ ] #2 Teams' exceptions to the rule (Sd(e.id), I_(e) and the flag t in the same check) are confirmed by one more read-only pass over the bundle chunk that defines them, and recorded here
- [ ] #3 OST doesn't list a chat whose last message is empty after the quiet-chat fill, except Teams' exceptions, with tests: an empty chat with nothing kept isn't listed; an empty chat with a kept message (pushed or from the delta) is listed; each exception is listed; a chat is listed again once a message comes
- [ ] #4 Re-measured against fresh Teams web and Teams desktop for OST Test 2: the same chats listed, and TASK-0707 AC #3's Chats badge the same as fresh Teams'
<!-- AC:END -->
