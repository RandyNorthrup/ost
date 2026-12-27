---
id: TASK-0996
title: Pasted pictures are kept owner-only and deleted after sending and at sign-out
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-22T15:18:00Z'
updated_date: '2026-12-27T04:44:00Z'
labels:
  - compose
  - privacy
  - 0.6.3
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A pasted picture (and Attach media's) is written to ~/.cache/ost/pasted/<uuid>.png (since 0.2.0) with default rights (the folder is not made owner-only; files 0644 under the usual umask; temp_dir when neither XDG_CACHE_HOME nor HOME is set) and never deleted: not after its message has gone, not at Sign out. Same treatment as a clip's recordings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The pasted folder is per profile, owner-only (0700), its files 0600; never the shared temp folder
- [x] #2 Sign out deletes the profile's pasted folder; at start, unnamed leftovers older than 7 days are deleted; deleting never follows a symbolic link
- [x] #3 A pasted picture still comes back with its draft after a restart
- [x] #4 Tests with red drills for each deletion path and for the rights
- [x] #5 Per-profile and owner-only, deleted at sign-out, the same way: documents copied for Open in app/Preview, calendar attachments opened with Preview, Report a problem screenshots, Recognition photos of a cancelled capture, the last voicemail audio (scope decided 2026-12-22)
- [x] #6 A test shows another signed-in profile's drafts and unsent outbox messages keep their files when one profile signs out
- [x] #7 A pasted picture's file is deleted once its message has gone (out of the outbox); one taken out of the box goes at the first start after 7 days once no draft or outbox entry names it (undo and an upload in flight may still need it), and at sign-out
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing sweep 2026-12-24: on main: #1 9913019aa, beb312363 (private_fs.rs::each_profile_has_its_own_folder, ::a_new_file_is_owner_only_and_never_over_a_link); #2 1cc87ffd1, 117887baa (account_files.rs::its_own_unnamed_files_go_at_start, private_fs.rs::the_sweep_takes_only_ours_old_and_unneeded); #3 117887baa (::its_own_unnamed_files_go_at_start); #6 1834da202 (::drawn_pictures_are_the_profiles_own). Not proven: #4 no recorded red drills; #5 calendar attachments, Recognition capture and the voicemail folder untested (ab9bc897e tests feedback and open/ only); #7 no test that a sent message's pasted files go into local_files (backend_chat.rs:14281, :9258).

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #4 open (no end-to-end 'sent' test, no drills recorded). #5 NO TEST for calendar attachments, Recognition capture and voicemail (runtime wipe: every remove_account_root test passes runtime None); calendar attachments go through save_unique with umask rights. #7 NO TEST for 'once its message has gone' (send_rich_as local_files + settle); start and sign-out parts tested, at 1 h.

2026-12-27, for its PR (branch task-0973-clip-files, with TASK-0995 and TASK-0973; written by a Claude cloud agent, reviewed here). Run 2026-12-27 on a cloud machine at c09343e8c (the same code, before the move to a newer main): 1213 desktop, 4733 engine and 166 other tests pass, the 18 new ones ten times in a row, clippy both ways, qmllint, every QML test and the nine coverage flows; every drill named here was red at the tests or the flow's step it should be:
- #4: backend_chat_sent_pictures_tests.rs, one test for each way a picture's file goes (sent, refused then retried, taken out of the box, a files message, a banner, sign-out) and for the rights; drills G1-G5, F2 and F3 of that order.
- #5: sign_out_takes_the_accounts_other_files (attachments, a report's screenshot, Recognition's photo, the voicemail: 0600 in 0700, gone at sign-out, another profile's left) and the coverage flow chat_sent_files, which reads the same files' rights as the app makes them.
- #7: a_pasted_pictures_file_goes_once_its_message_is_delivered and the flow (sent); one_taken_out_of_the_box_goes_at_a_later_start (left behind). Reworded 2026-12-27 from "goes at the next start" to "goes at the first start after 7 days" (coordinator): the same rule as #2, unnamed leftovers go once they are older than 7 days.
- After that run, a problem report's names: a new screenshot takes the highest attached number + 1 and a pasted picture the first free number, so neither is written over one still there. tst_feedback_screenshots.qml (the window's own Capture and × buttons, the backend a stand-in; red with the old names) and account_files.rs::a_pasted_image_never_replaces_one_there (on a test PC; without the step to the next number it is red at the paste after the deletion, "File exists").
- Moved onto the main with #1095, whose render_own_clip makes a rendered clip owner-only and removes it when the render fails; that side was taken whole.
Not covered by a test: the camera itself and a picture pasted from a real clipboard into a report, and the refusal of a cropped event picture that could not be saved.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pasted and drawn pictures, previewed attachments, report screenshots, Recognition's photos and the last voicemail are owner-only from the moment they are made and gone at sign-out. A picture sent with a message goes once the message has been sent, or at the first start after 7 days when nothing names it. A new picture in a problem report no longer replaces one still there.
<!-- SECTION:FINAL_SUMMARY:END -->
