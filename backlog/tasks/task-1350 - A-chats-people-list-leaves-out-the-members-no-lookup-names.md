---
id: TASK-1350
title: A chat's people list leaves out the members no lookup names
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T21:16:00Z'
updated_date: '2026-12-28T01:08:00Z'
labels:
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
chat_members (src/api/chat.rs) drops every member whose name neither the profile service nor Graph gives: for instance a deleted account, anyone at all while the profile request is refused, someone on Teams free while their own service fails. They silently go from the People list, the header's count, the people Remove works on and Add people's "already in the chat". On main and in every 0.6 release (found while a live check's roster was read, 2026-12-27).

What Teams does (its web client's code, read 2026-12-27): the chat's roster lists and counts every member; one without a profile is "Unknown User". The lists to pick from by name (@mentions, the call's suggestions) leave unknown people out. An unknown person is asked for again, at most once an hour after two failures, and after five no more for days. A bot is a member of a chat of two only: a larger chat lists its bots apart.

The same line leaves the bot out of a chat with only the bot and you, so OST never asks whether that bot takes messages: "You cannot send messages to this bot" (Teams shows it for a one-to-one with a bot whose app is notification only) could never show.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A member no lookup names stays in the People list as "Unknown user" and can be removed; the header's count and the list agree
- [x] #2 A name that couldn't be looked up is asked for again while the chat stays open, ever more rarely, and no request goes out per person
- [x] #3 Every other user of the members decides on purpose: a list to pick from by name leaves the nameless out, the others keep them
- [x] #4 A one-to-one chat with a bot that only sends notifications says "You cannot send messages to this bot"
- [x] #5 Tests: profiles refused, one member missing from the answer, a Teams free member, a chat with a bot; red without the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read what Teams does with a member without a profile, in each place OST uses the chat's members.
2. chat_members returns everybody: names from the profile service, then Graph in batches, then what was read before; an empty name when nobody knows it. The two profile services fail apart.
3. The open chat, a chat's window and a call read the list again while a name is missing, after 1, 4, 16 and 60 minutes.
4. Every user of the list decides: people lists say "Unknown user", lists to pick from by name leave them out; what is sent names people by id.
5. A bot stays a member of a chat of two, so that whether it takes messages is asked.
6. Tests for each, red without the change.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence. Cloud runs t1350a (2026-12-27, the three commits on main cab98879f: every test, 6563 ran, 0 failed) and t1350b (2026-12-28, the same commits on the later base with TASK-1153's work: 6682 ran, 0 failed); Clippy clean in both builds. QML: tst_unknown_members and tst_breakout_person_record on Qt 6.11.2 and 6.10.2.
- #1: tst_unknown_members test_the_people_list_and_the_count_have_everyone (list and header count agree, and each row has the person's id, which is what Remove goes by); a_chats_members_all_list_when_profiles_are_refused.
- #2: a_name_nobody_knows_is_asked_for_ever_more_rarely_then_no_more (1, 4, 16, 60 minutes, then none), a_list_with_every_name_is_read_once, an_older_read_stops_when_the_list_is_read_anew; Graph is asked for up to 20 names in one request (a_member_missing_from_the_profiles_is_listed_and_named_later). A chat's own window: test_a_window_asks_for_the_names_again.
- #3: a_list_to_pick_from_by_name_leaves_the_nameless_out, test_a_list_to_pick_from_by_name_leaves_them_out (mentions, Find in chat's From), test_who_a_request_is_from; breakout_people_are_placed_by_id_without_a_name and tst_breakout_person_record (a breakout room gets the id, never our words).
- #4: a_bot_is_a_member_of_a_chat_of_two_only, a_chats_bot_is_listed_and_not_asked_for_its_presence, test_a_chat_with_a_bot_that_takes_no_messages (the bot is asked about, and the box then says it).
- #5: twelve faults put in one at a time (t1350a), each red in exactly the tests written down before the run; a thirteenth, our word sent as a breakout person's name (t1350b), red in the two written down and in one more test that checks the same record.
Not seen live: neither an account without a name nor a bot that only sends notifications.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A chat's members without a name stay in its list as "Unknown user" and count; only the lists to pick from by name leave them out. A name read once is kept, a missing one is asked for again after 1, 4, 16 and 60 minutes while the chat stays open, twenty people to a request, and the two profile services fail apart. A bot is a member of a chat of two, so OST asks whether it takes messages and says when it doesn't. A breakout room gets people by id, without a name of ours.
<!-- SECTION:FINAL_SUMMARY:END -->
