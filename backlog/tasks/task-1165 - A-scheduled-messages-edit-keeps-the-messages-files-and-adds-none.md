---
id: TASK-1165
title: A scheduled message's edit keeps the message's files and adds none
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-25T17:53:00Z'
updated_date: '2026-12-28T01:34:00Z'
labels:
  - bug
  - compose
  - scheduled
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A scheduled message's edit box offers Attach files, but edit_scheduled never sends what is attached: the file silently doesn't go and nothing says so (0.6.0 to 0.6.7, main). Worse, api::scheduled::edit PUTs a whole new body and carries over only clips, their references and a Loop component, so a scheduled message Teams made with files (Teams 26304's pre-send checks don't refuse files with a schedule) loses them at any edit in OST, without a word. For 0.6.8: the edit carries the files over unchanged, and a scheduled edit adds no files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Editing a scheduled message carries its properties.files over byte for byte, in whatever form the draft holds them (a JSON string, an array, or anything else, never parsed and rebuilt)
- [x] #2 A scheduled message's edit box offers no Attach files and no clip, in a chat, a channel post's thread and a post window, and its message's files show without a remove button
- [x] #3 Every other key a ScheduledDraft's message holds is listed with whether the edit's body sets it or drops it, and anything a person would notice missing is carried over or has a task
- [ ] #4 Removing a file from a scheduled message in its edit is honoured as Teams does (parity, main)
- [x] #5 Tests in the scheduled API's own tests (files as a string, as an array, an edit without files) and the QML edit box in all three places, each with a red drill
- [ ] #6 Live on Teams 26334: a message scheduled with a file in Teams and edited in OST keeps its file, and goes out with it at its time
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Known limit (coordinator, 12-25): links_still_in matches with contains, so https://x/a counts as still there when only https://x/ab is.

Built so far (#1016): on main, the 0.6.8 commits 1960af3a9 and f602b55a6 carried forward (87e820779, 189ca4beb): the edit keeps the draft's files byte for byte and everything else it doesn't show (link previews, cards, a post's fields, media references), reads the list first and changes only a draft still waiting; the edit box offers no Attach and sends no files or clip in a chat, a channel's posts and a post window. Tests: the scheduled API's own, the QML edit box in all three places and the node source test, as on the release branch (each drilled red there). AC #6 (live on Teams 26334) is still open.

State check 2026-12-26 (meetx, main babc5d5f7): #1 from a_drafts_lists_keep_their_form (src/api/scheduled.rs:781: files as a string, an array and an unknown form, each the same value in the PUT) and an_edit_keeps_the_drafts_files_as_they_are (scheduled_net_tests.rs:235: Teams' own string, byte for byte); drill r9b (files not carried) red at its own assert on 0.6.8's 8d39300a7. #2 from tst_scheduled_edit_box.qml (no Attach, no files or clip in what Done sends, the message's files without a remove button) and scheduled_edit_boxes.test.mjs (each of the three places sets it); drills q1-q4 and n1-n3 each red on the release branch. #3 from an_edit_takes_nothing_off_that_it_doesnt_show (scheduled.rs:686): its allowed list names every key the edit sets or drops, and any other key that changes fails it; drills r10, r11, r12, r13 and r17 red. The asserts are unchanged on main (the forward only moved the list read to drafts::page and the QML test to the Backends registry). Drill records (local): ~/.cache/ost-agents/meetx/r068/release-table.txt and r068/drills1165/. Not ticked: #4 isn't built: OST's scheduled edit box keeps the files and offers no remove; whether Teams 26334 lets you remove a file when editing a scheduled message is to be read in Teams first, then a task if it does. #5: the API cases are there (string, array, unknown form; an edit without files sends "[]", scheduled_net_tests.rs:145) and the QML ones are drilled, but only the files-not-carried drill is recorded on the API side: a drill red at the array form's own assert and one at the no-files assert are missing. #6: the live check runs 2026-12-26 15:45 UTC (s1165f) on a harness build of main 23db13952.

- Where Teams offers Schedule message (read in 26334, 12-27): in the compose "+" it is one of Teams' built-in compose apps, kept only when the service's settings have Schedule message on and its entry point is "app and context" (both are the defaults), and the chat is not being edited, not cross-posted and not a bot session. On testpc2 as OST Test 5 in "OST TEST 1165" (look 2, 06:52) it was not in "+": 7 named recent apps and 15 items with no name, no clock button, and no menu on Send's right-click with an empty box. So the service sends Test 5 other values, or that chat is one of the kinds left out; the next look reads just those two values for Test 5 and the names of the 15 items by mouse-over before the legs are run again.

#5 (2026-12-28): the two missing drills are done. Each form has a test of its own now: an_edit_keeps_files_held_as_an_array was red with the array form turned into something else, an_edit_of_a_draft_without_files_sends_none was red with its files not sent as "[]"; both by the cloud agent that wrote the tests, as its report says. The files as a string: an_edit_keeps_the_drafts_files_as_they_are and, for what OST schedules itself, an_edit_keeps_the_files_ost_scheduled. The edit box in all three places was drilled before (q1-q4, n1-n3 above). #4 and #6 stay open.
<!-- SECTION:NOTES:END -->
