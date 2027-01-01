---
id: TASK-1263
title: Read by N of M isn't asked for while your own read receipts are off, as Teams
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-27T03:41:00Z'
updated_date: '2026-12-27T19:17:00Z'
labels:
  - chat
dependencies:
  - TASK-1177
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while TASK-1177 was built (2026-12-27), from the code. With your own read receipts switched off, a message's menu still shows "Read by N of M": msgactions::readers (src/api/msgactions.rs:630) asks for the others' read horizons without the rule Seen follows (reads_horizons, src/api/messages.rs:6689, TASK-0916). And a Seen in a chat's kept copy stays after the switch is turned off.
Teams 26334 (shared worker, resolver membersConsumptionHorizon) takes both from one place and decides before it asks: the policy isn't "None", the chat isn't your notes, a new chat, a preview or a channel, it has 2 to 20 members, and the policy says "Everyone" or your own switch isn't off. Otherwise it asks nothing and the menu shows "No receipt info available".
After TASK-1177 is on main, which adds the policy to the rule: readers follows the whole rule, and the open chat's Seen follows your own switch as it follows the policy there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With your own read receipts off, Read by asks no read horizons and shows what Teams shows; the same in a chat of more than 20 members and a chat with a bot
- [x] #2 With the policy at Everyone, Read by works whatever your own switch says
- [x] #3 Turning the switch off takes a Seen in the open chat and in a kept copy back without a reload
- [x] #4 Tests for each, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A correction to the description: Teams' menu has no Read by row without an answer. "No receipt info available" is another place's text, and OST shows no row either.

AC #1, #2: msgactions::readers (src/api/msgactions.rs) follows the rule Seen follows, members first. read_by_is_asked_only_where_seen_is (src/api/messages_net_tests.rs) has ten kinds of chat and setting, each with what is asked and what comes back; test_read_by_is_there_only_with_readers (desktop/tests/tst_message_host_bound_rows.qml) has the menu's row.

AC #3: the_open_chats_seen_follows_your_own_switch (desktop/src/backend_net_tests.rs): the open chat's Seen goes when the switch is turned off, a kept copy's when it is drawn; turned on again, the positions are read once. Under the policy "Everyone" nothing changes and nothing is read.

AC #4, cloud run 2026-12-27: 6,396 tests passed, 0 failed, and ten repeats; five broken-on-purpose changes in the app's code and two in the menu, each red in its own test at the words written down before.

Not seen live: that Teams' open chat loses its Seen when you come back from Settings is read from its code (26334, the query runs again each time the chat is shown). A look is on the list.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Read by and Seen follow one rule, decided before anything is asked: your own read receipts, the organization's policy and the chat's members. Without an answer the menu has no Read by row. The open chat's Seen follows the switch in Settings at once.
<!-- SECTION:FINAL_SUMMARY:END -->
