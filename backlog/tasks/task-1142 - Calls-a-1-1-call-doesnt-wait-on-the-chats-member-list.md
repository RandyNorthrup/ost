---
id: TASK-1142
title: 'Calls: a 1:1 call doesn''t wait on the chat''s member list'
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-25T12:04:00Z'
updated_date: '2026-12-27T19:07:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A 1:1 call that starts from a chat with no callee (the chat's call button, a call back from history, the harness's call command) asks the chat service for the chat's members first, to find who to ring. When the chat service throttles (HTTP 429, OST then holds calls for 3 minutes), that read fails and the call ends before it rings: "outgoing call ended: Chat GET .../threads/... failed: HTTP 429" (seen 2026-12-25 09:46:49 UTC on test accounts). A 1:1 chat's id names both people (19:<oid>_<oid>@unq.gbl.spaces), so the other person is known without any read; only group chats need it. 0.6.0 behaves the same.

A bot's 1:1 chat has the same id shape (19:<you>_<app id>@unq.gbl.spaces), its other member 28:<app id>: the id is not used for a chat the chat list knows as a bot's, nor when the members as last read name someone else; then the members decide, as before.

Also: inviting someone into a meeting's call (or a channel's) read that chat first only to find it is a meeting's or a channel's, where Teams never adds the invitee to the chat. The id already says so; that read goes too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A call from a 1:1 chat whose id is 19:<oid>_<oid>@unq.gbl.spaces takes the callee from the id (the oid that isn't the signed-in user's) and makes no chat-service read before it rings
- [x] #2 A group chat or any other id still reads the members as now, and a failed read still ends the call with the reason shown
- [x] #3 A net test with the chat service answering 429 shows the 1:1 call's callee found without a read
- [x] #4 A test shows an id that names the signed-in user twice, or not at all, isn't taken as a 1:1 callee
- [x] #5 A test shows a chat known as a bot's, or with known members naming someone else (a 28: member), isn't taken from its id
- [x] #6 A net test shows an invite into a meeting's chat, a breakout room's or a channel makes no chat read, also while the chat service answers 429
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
State check 2026-12-26 (main 169e81628): on main through #982.
- #1, #3: src/calling/outgoing_net_tests.rs a_1to1_chat_id_names_the_callee_while_the_chat_service_throttles (429, no request made).
- #4: src/calling/outgoing.rs a_1to1_id_names_exactly_one_other_person_or_no_callee.
- #5: src/calling/outgoing.rs a_bots_chat_or_other_known_members_give_no_callee_from_the_id.
- #6: src/api/msgactions_net_tests.rs a_call_invitee_to_a_meeting_or_channel_reads_no_chat (429, no request made).
Open: #2. A group's members are still read, but no test shows a failed read ending the call with the reason. Needs a small net test, no slot.

2026-12-27, #2 (66b087339, on main with #1159; CI run 52131463812 green at #1159's head ab984e8c4, merged 2026-12-27 19:02 UTC; each test was red with its part of the code broken, as #1159's text says): src/calling/outgoing_net_tests.rs a_throttled_member_read_ends_a_group_chats_call_with_its_reason. A group chat's id, and one that looks almost like a 1:1's, each make exactly one read of the thread's members; answered 429 the call ends with "HTTP 429" and no invitation goes out.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A call from a 1:1 chat takes the callee from the chat's id and reads nothing before it rings, so a throttled chat service no longer stops it. A group chat still reads its members, and a read that fails ends the call with its reason. Net tests for each case (#982, #1159).
<!-- SECTION:FINAL_SUMMARY:END -->
