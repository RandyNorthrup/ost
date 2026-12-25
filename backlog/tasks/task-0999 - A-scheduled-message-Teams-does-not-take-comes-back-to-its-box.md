---
id: TASK-0999
title: A scheduled message Teams does not take comes back to its box
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-22T16:37:00Z'
updated_date: '2026-12-25T22:30:00Z'
labels:
  - compose
  - 0.6.3
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Pressing Send on a scheduled message clears the box and its draft at once; the message then goes to Teams' drafts to wait for its time. When that request fails (offline, throttled with a 429, refused), OST only showed "Failed to schedule." and the message was gone: its text, pictures, quote, Urgent flag, time and recorded clip.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A scheduled message Teams does not take is back in the box of its chat or thread when that box is shown, else in that chat's kept draft ahead of anything typed there since: its text, pictures, quote, delivery option and time; the status line says so
- [ ] #2 Never under another sign-in: after a sign-out or another account's sign-in it is not put back
- [ ] #3 Its pictures' and recording's files on this device stay while it is back in a box or draft; they go only once it is scheduled
- [ ] #4 A test fails the request (offline and 429) and finds the message back whole, in a chat, in a thread reply and in a channel post
- [ ] #5 Its recorded clip goes back in the box when that box has none; otherwise its recording is moved to a folder of its own in Downloads and the person is told where
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing sweep 2026-12-24: code on main (4b25ad82b), none proven: the only test (backend_net_tests.rs::a_message_that_couldnt_be_scheduled_comes_back_whole) feeds the kept draft; nothing fails the schedule request (offline, 429) or checks the box taking it back, the status line, the sign-in check (#2), files kept on failure (#3) or the clip back into a box (#5).

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #1 NO TEST: schedule_outgoing's Err arm gives back (4b25ad82b) but a_message_that_couldnt_be_scheduled_comes_back_whole calls back_draft/returned_draft directly; no failing schedule, box or status line asserted (and give_back says 'back in its box' for the kept-draft case too). #2 NO TEST (give_back_to's session check). #3 NO TEST (release_files_of only on Ok). #4 NOT BUILT (no offline/429 failure of POST users/ME/drafts). #5 partly tested (keep_unsent to Downloads); the toast and clip-back are source checks only. Live: linuxlt OST Test 1, schedule offline with picture, quote, Urgent and clip: back in box with status; with another chat shown; with a sign-in change before the failure.

Backlog collection 2026-12-25 (meetx): not a duplicate of the task for an EDIT of a scheduled message failing (this one is the first schedule SEND failing), nor of compose's task for a message with files that cannot go (its own note says the same). All stay.
<!-- SECTION:NOTES:END -->
