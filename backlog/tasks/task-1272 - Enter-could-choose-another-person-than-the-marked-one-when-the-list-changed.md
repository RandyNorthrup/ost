---
id: TASK-1272
title: Enter could choose another person than the marked one when the list changed
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-27T04:19:00Z'
updated_date: '2026-12-27T20:02:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In many of OST's lists Up and Down move a mark kept as a row number, and Enter acts on whatever is in that row when it is pressed. When the rows change by themselves in between (a search answer that comes after the typing stopped, a second answer for the same text, people joining or leaving a call, apps or people loaded late), the row number stays and Enter acts on somebody else than the one marked and announced. Found by a scan of main 619f626e5 (2026-12-27, meetx) after TASK-0857's keyboard rounds met it in their pickers.
Where Enter acts outside the app at once: the call's People pane invites (rings) the marked person into the live call (PeoplePane.qml); the search box's /call places a call to the marked person (TitleBar.qml pickSlashPerson); the voicemail, forwarding, call group, delegate and interpreter pickers in Settings save the marked person at once (VoicemailTransferPicker.qml, fixed in TASK-0857's round d, not on main yet); the search box's / commands set your status (the list grows when the apps load).
Elsewhere Enter adds a chip, inserts a mention or opens a chat: the search box's suggestions and go-to, New chat's To line, the message box's @mention popup, the meeting options' people picker, a channel's meetings organizer filter, the status note's @mention. (PeopleTagPicker and SharePeoplePicker: TASK-0857 round d; PersonalEventPage: round a; PeopleView's Add contact: round g.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A shared helper keeps a list's mark by its item's key, not its row, with a Node test; every list named in the description that is not in a running keyboard round uses it
- [x] #2 A new answer that keeps the marked item keeps the mark on it, wherever it now stands; Enter acts on that item; one test per list, with a red drill each
- [x] #3 A new answer without the marked item: Enter acts on nobody else, it marks and announces the first, as TASK-0857 round a's attendees do; a second Enter acts; tested
- [x] #4 Where Enter acts outside the app at once (the call's invite, /call, the status commands, and the Settings pickers once round d is on main) the test sends a new answer between the arrow and Enter and shows the marked one is the one invited, called, set or saved
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. mark_key.mjs: a list keeps the key of the item the arrows went to; at(), enter() and moved(), with a Node test (part A, #1125).
2. Part A: where Enter acts outside the app at once (Settings' pickers, the call's invite), Add people / Share contact, and the search box with its commands, /call and go-to.
3. Part B: New chat's To line, the message box's and the status message's @ lists, the meeting options' people picker, the organizer filter of a channel's Meetings.
4. One test per list for "the mark goes along" and one for "gone: Enter only marks the first", each with a red drill.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27 (meetx), part B. Every list the description names now keeps its mark by key, except the ones in TASK-0857's rounds a, d and g (PersonalEventPage, SharePeoplePicker, PeopleView's Add contact).
Tests: tst_picker_marks.qml and tst_search_marks.qml (part A, #1125; go-to's two tests are new), tst_list_marks.qml (New chat, both @ lists, meeting options, organizer filter). Both Qt versions, 6.10.2 and 6.11.2.
Drills, two per list, each red where it was written down before its run. The mark is a row number again: red at "stays on B" / "went along" and at the gone case (part A's lists in the cloud, 1272a; part B's and go-to here). Enter takes the first when the marked one is gone: red where nobody may be added, rung, saved or opened (all lists, here).
#4: test_invite_rings_the_one_marked, test_call_rings_the_person_marked, test_a_status_set_is_the_one_marked and test_the_mark_stays_on_its_person (Settings' pickers) each send a new answer between the arrow and Enter. The status one stays green with a row number too: the apps come after the commands, so a status never changes its row. What moves in that list is More apps (test_apps_late_in_the_slash_list, red in its drill).
Left as they are, not named here: FindPane and the list of who reacted keep a row number.
The message box's bot menu (Codex's finding on #1165): two rows could share a name, a command and Settings or two commands, and so a mark. bot_menu.mjs gives each row a key of its own. Its test was red before the fix, and red with the Settings row keyed like a command.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Up and Down now mark a person or item by its key in the lists the description names, so Enter takes the one you went to even if the rows changed in between; if that one is gone, the first Enter only marks and announces the first. Part A (#1125): the call's invite, Settings' pickers, adding people, the search box with /call, its commands and go-to. Part B (#1165): New chat, the message box's and the status note's @ lists, meeting options, a channel's Meetings. Three lists come with TASK-0857's keyboard rounds: PersonalEventPage, SharePeoplePicker, PeopleView's Add contact. Tested per list on both Qt versions with red drills; not compared live with Teams, which no criterion asks for.
<!-- SECTION:FINAL_SUMMARY:END -->
