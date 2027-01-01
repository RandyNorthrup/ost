---
id: TASK-0998
title: 'Open in app: changes saved to the copy are never lost'
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-22T16:37:00Z'
updated_date: '2026-12-27T18:52:00Z'
labels:
  - compose
  - 0.6.3
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Open in app saves a copy of a OneDrive or SharePoint document on this device and opens it in the desktop app for its type. People edit that copy, press Save there and expect the change to be in Teams. It isn't: the change stays in the copy, and the next Open in app replaced the copy with the file from Teams, so what was saved there was lost. OST should never write over or remove a copy someone changed, and should say plainly that it is a copy.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A copy changed since OST wrote it (saved from its app) is never written over: Open in app keeps it and saves the new copy under a name of its own beside it
- [x] #2 When OST clears its copies, a changed one is first moved to a folder of its own in Downloads, and the person is told where
- [x] #3 Opening a document in its app says that it is a copy: "You're editing a copy. Changes you save don't go to Teams." (Teams' or the spec's wording if there is one)
- [x] #4 Copies earlier versions left: only those surely never changed (written once, untouched since) are removed; the rest are moved to Downloads once, in a folder of their own, and the person is told
- [x] #5 Tests show what must survive: an edited copy, a link in a copy's place and its target, a file already in the Downloads folder
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing sweep 2026-12-24: #1, #2, #5 on main (1a36ebc46, 64a0a1bc4, 09434a053): src/api/drive.rs (an_edited_copy_is_never_written_over, a_copy_saved_during_the_download_is_kept), desktop/src/account_files.rs (an_edited_copy_is_moved_to_downloads_not_deleted, earlier_versions_copies_are_moved_never_deleted, sign_out_notices_wait_for_the_next_start). Not proven: #3, no test asserts the "You're editing a copy" notice (FileActions.qml:350, backend_files.rs:1879). #4, 09434a053 moves every earlier copy, the unchanged ones too; none is removed as the criterion says.

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #3 NO TEST: the 'You're editing a copy. Changes you save don't go to Teams.' toast (FileActions.qml open_app, backend_files.rs, 1a36ebc46) is in no test; live: linuxlt, OST Test 1, a OneDrive .docx in a chat, Open in app, read the toast. #4 NOT BUILT as worded: 09434a053 moves every earlier copy and removes none (earlier_versions_copies_are_moved_never_deleted asserts that); the criterion or the code has to change (coordinator).

coordinator, 2026-12-25: AC #4 ticked as ruled: earlier versions kept no record of what they wrote, so no copy is 'surely never changed'. All of them are moved, none removed, and the person is told.

2026-12-27, #3 met on every way a document opens. A document attached to a calendar event opened without the notice; it says it now (link_gate::edited_locally, MeetingForm.qml). Tests: opening_a_document_in_its_app_says_it_is_a_copy (desktop/src/backend_net_tests.rs) for a chat file; desktop/tests/tst_open_in_app_notice.qml for Open in app and an event's attachment; the flow chat_sent_files for the event's answer. Cloud run 2026-12-27: 6,440 Rust tests passed, 0 failed; four broken-on-purpose changes in Rust and four in QML, each red in its own test. Not looked at live.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A copy someone changed is never written over or removed, and opening a document in its app always says that it is a copy.
<!-- SECTION:FINAL_SUMMARY:END -->
