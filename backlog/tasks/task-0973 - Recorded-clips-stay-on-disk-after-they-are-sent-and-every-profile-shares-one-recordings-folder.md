---
id: TASK-0973
title: >-
  Recorded clips stay on disk after they are sent, and every profile shares one
  recordings folder
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-22T06:41:00Z'
updated_date: '2026-12-27T04:43:00Z'
labels:
  - compose
  - clips
  - privacy
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while tabulating TASK-0953 (a compose box clip: state x event) for 0.6.2. The recorder writes to ~/.cache/ost/recordings (desktop/src/backend.rs recordings_dir), one folder for every OST profile and account. A clip sent from the box (Conversation sendCompose, sendWithClip) or held and sent for a new chat keeps its local recording there: nothing removes it once the clip is stored and sent, so camera and screen recordings pile up on disk, readable by every other profile on the device (another account added to OST, a second person who signs in). 0.6.0 also left behind the recordings of every clip it ever sent or dropped at a crash. Make the recordings folder per profile, remove a clip's recordings once its message is sent (or the clip is removed), and clean up what earlier versions left. Privacy and disk space: high, right after the compose agent's held work for main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each OST profile records into its own folder under its profile's cache, owner-only (0700), and remove_recorder_file / save_recording accept only that profile's folder
- [x] #2 A clip's local recordings (its file, or an edited clip's parts) are removed once its message is sent, from the box or as a held first message
- [x] #3 At start, recordings and pasted pictures that earlier versions left in the old shared folders are deleted only when OST named them, no profile's draft or outbox names them, and they are older than 7 days; nothing else there is touched. A recording that wasn't sent is never removed sooner than that
- [x] #4 Tests for each, with a red drill that leaves the files
- [ ] #5 A clip whose Send was pressed while it was still being stored keeps its recording at a normal quit (TASK-0953, 0.6.2): at the next start it is back in its chat's box (the message's text is that chat's draft), or removed when its chat or account is gone; this needs a record of which chat and account each kept recording belongs to, written when it is kept
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing sweep 2026-12-24: #1 on main (beb312363, 9913019aa): src/private_fs.rs::each_profile_has_its_own_folder, ::its_folders_are_made_owner_only_and_old_open_ones_closed. Not proven: #2, no test that a sent clip's files go into its outbox entry's local_files (backend_chat.rs:4847, :9166); #3, the start sweep (117887baa) takes the profile's own unnamed recordings from 1 h old (account_files.rs OWN_MIN_AGE), not a day, and the old shared folder's only from 7 days; #4, no recorded red drill; #5, no record of a kept recording's chat and account and nothing restores it, so the start sweep deletes it (reported to the coordinator 2026-12-24).

- #5 (2026-12-25): such a clip's recording is kept at quit but named in no state file (clean_up_at_start reads only outbox and drafts), so a start more than an hour later deletes it, never offered again. the held file planned for New chat's kept messages covers it: the box whose Send was pressed and a first message with send become held items (main only).

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #1 ticked, but its named tests don't cover the remove_recorder_file/save_recording half (backend_helper_tests::files_inside_a_folder_are_resolved_not_read_as_text does). #2 NO TEST: send_clip's local_files and outbox settle/remove_where (beb312363) untested end to end (only release_local_files_with). #3 NOT BUILT as worded: clean_up_at_start takes own files from 1 h and the old shared folder from 7 days (the clip-recordings deletion task's ticked 7-day criterion and this one's day disagree), and a held message's recording is named nowhere, so it goes after 1 h. #5 NOT BUILT: nothing restores a clip whose Send was pressed. #4 open.

coordinator, 2026-12-25: AC #3 replaced with the numbers the shared-folders clean-up on main uses (account_files.rs LEGACY_MIN_AGE). The old words were: "At start, recordings left in the old shared ~/.cache/ost/recordings by earlier versions, and recordings in the profile's own folder older than a day that no box or held message uses, are removed". Not ticked. account_files.rs earlier_versions_leftovers_go_once_and_only_those asserts the old shared folders' part: 7 days, OST's names only, a draft or outbox naming it keeps it. But its_own_unnamed_files_go_at_start asserts the profile's own folder drops unnamed files after OWN_MIN_AGE, 1 hour. That is sooner than 7 days for an unsent recording nothing names, so the new 'never sooner' wording isn't met by a test. Open question to the coordinator: whether the own folder's 1 h stays, or #3's last sentence is about the shared folders only.

- #3 decided by the coordinator, 2026-12-27: the profile's own folder keeps what no draft and no message names for 7 days too, not one hour (OWN_MIN_AGE); a clip that was sent or taken out of its box goes at once, as before. Its test, its_own_unnamed_files_go_at_start, asks for that now (six days old stays, seven goes). This replaces the open question in the note above.
- 2026-12-27, for its PR (branch task-0973-clip-files): #2 a_clips_files_go_once_its_message_is_delivered (from the box) and the coverage flow chat_sent_files (from the box, and as a new chat's held first message); #3 its_own_unnamed_files_go_at_start, a_start_takes_only_old_recordings_nothing_names, earlier_versions_leftovers_go_once_and_only_those; the recorder's pictures: tst_clip_recorder_files.qml. Run 2026-12-27 on a cloud machine at c09343e8c (the same code, before the move to a newer main): 1213 desktop, 4733 engine and 166 other tests pass, the 18 new ones ten times in a row, clippy both ways, qmllint, every QML test and the nine coverage flows; red as they should be: G1 (the start's sweep, 8 tests), G3 (the clean-up after a delivery, 7) and F1 (the held first message's files, the flow).
- #5 stays open: nothing records which chat a kept recording belongs to, so nothing puts it back in its box; it now stays 7 days instead of one hour.

Built so far: what the recorder records, draws or renders is owner-only, goes once its message has gone or it was thrown away, and after 7 days when it was never sent. Open: #5, a clip sent while it was still being stored, back in its chat's box after a quit.
<!-- SECTION:NOTES:END -->
