---
id: TASK-1366
title: >-
  Switching 1:1 chats never asks for a person's picture under the last chat's
  name
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-28T00:50:00Z'
updated_date: '2026-12-28T03:29:00Z'
labels:
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code of main on 2026-12-28; not measured.

Opening another chat sets the chat's id first and its name a moment later. The header's picture asks as soon as either changes, so it asks for the next person's picture under the last person's name, then again under their own: one request too many at every switch between two 1:1 chats, once for each such pair of names.

For someone without a photo the service draws the picture from the name it is asked with, so that first request brings the next person's circle with the last person's initials. It is kept in the picture cache as one of theirs. It can show:

- In an avatar that has no name for the person yet (a profile card opening, a list before its names are there): it takes the person's newest kept picture, whatever name it was asked with. The wrong initials stay until the name is known, and an avatar that never gets a name keeps them until OST is closed.
- In the header, when the picture under the right name can't be fetched: the wrong one stays instead of the initials OST draws itself.

While both requests work, the header itself shows the right one: the id and the name change within one step, before anything is drawn.

A group chat's picture is the same whatever its name (TASK-0935 has that part): this task is about people.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Switching from one 1:1 chat to another asks for the next person's picture once, under their own name; the header's picture is as quick as before (a kept picture on the first frame)
- [x] #2 No picture is asked for or kept under another person's name, in the header or in any other avatar whose person and name change one after the other
- [x] #3 Wrong initials that are in the cache already don't come back from it: not in an avatar without a name, and not when the right picture can't be fetched
- [x] #4 A person's own picture still shows at once in an avatar without a name yet (TASK-0853)
- [x] #5 Tests: the requests of a switch between two chats, and a kept picture with another person's initials; red without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The avatar shows what is kept as soon as the person or the name changes, and asks the service once both have (a new call, photo_kept, that asks nothing).
2. A picture found under a name that wasn't the person's goes as soon as theirs is there.
3. A kept picture says that it was asked for by the person's own name; the lookup by id alone takes only such a picture.
4. Tests for the requests of a switch and for the cache as an earlier version left it; red without the change.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Where: Avatar.qml (ask, askService, show), photo_kept in backend_qobject.rs, by_their_name and store_photo in backend.rs. It is in the avatar itself, so lists, cards and call tiles have it too. "One after the other" means within one step, before OST handles the next event: that is how the header's id and name change (select_chat).

#1, #2: tst_avatar_person_change.qml. The header's avatar with the next person's id before their name, and the other way round: one request, under their own name; a kept picture is there within the change, before anything is drawn. With the Avatar.qml of main before this, seven of the eight rows are red (all but the fuller name for the same person).

#3: a picture kept under the last person's name isn't left in the header when the right one can't be fetched (same file), and isn't found by the person's id alone (a_picture_kept_under_another_persons_name_is_not_found_by_id). A picture's <key>.checked file has content now when it was asked for by the person's own name; earlier versions left it empty or wrote none.

#4: a picture found by id alone still shows at once and stays until the one by name is there (same QML file; tst_avatar_placeholder.qml is unchanged and passes). For pictures kept by an earlier version this holds once they have been checked again, which happens the first time an avatar with the name shows them; until then an avatar without a name draws the person glyph.

#5, evidence (cloud run on b0b654108, the same change on main 2f6a9b293, 2026-12-28): Clippy clean in both builds, QML lint clean, 1614 desktop tests, 0 failed; five drills in the cache's code each red exactly at the predicted assertion. The masked meeting walk passes, and names the hidden person's kept photo when photo_kept leaves the masking out. The unit tests and their drills come from a repeat: the run's script asked for a library target the desktop doesn't have, so its own unit test runs ran nothing, and the same runs were then made without that option, outside the order.

Only read in the code, no test holds it: photo_kept doesn't remember the picture it finds, so the daily check of a kept picture still happens. Not seen in the running app against Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Switching between two one-to-one chats asks for the next person's picture once, under their own name. A picture an earlier version kept under someone else's name is no longer shown.
<!-- SECTION:FINAL_SUMMARY:END -->
