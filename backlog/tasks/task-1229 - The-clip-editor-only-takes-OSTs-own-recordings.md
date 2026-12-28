---
id: TASK-1229
title: The clip editor only takes OST's own recordings
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-26T23:20:00Z'
updated_date: '2026-12-27T01:13:00Z'
labels:
  - security
  - recorder
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
render_clip (desktop/src/backend_qobject.rs) takes the paths of the recordings and the music from the recorder's edit as they are. Saving and removing a recording already check that the file is one of the recorder's own (file_inside with recordings_dir, desktop/src/backend.rs): links and .. are resolved first. The clip editor should ask the same way, so that it only takes OST's own recordings whatever its caller hands it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every recording in an edit is taken only when it is a file inside the recorder's own folder as the file system resolves it, by the same file_inside that save_recording and remove_recorder_file use (no second check)
- [x] #2 The music is taken only from the folder OST fetches it into, by the same check
- [x] #3 The finished clip is written only into the recorder's own folder, never through a link already there
- [x] #4 Anything else refuses the whole clip, in words the log and the clip's box get, and nothing is rendered
- [x] #5 Tests: a path outside, one with .., and a link inside the folder that points out are refused, each red without the check; a normal clip still renders
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
render_own_clip (desktop/src/backend.rs) checks every part with file_inside against recordings_dir and the music against music_dir (which fetch_music now uses too), and makes the clip's file with private_fs::create_private_file; a clip that fails leaves no file. render_clip (backend_qobject.rs) hands its error to the log and to the clip's box as before.

Evidence, a Claude cloud machine (Ubuntu 26.04, Qt 6.10.2, 2026-12-27), on the commit before the rebase: cargo test for clip, files_inside and an_edit_renders, 38 passed. One line changed at a time, each time only the_clip_editor_only_takes_osts_own_recordings red, at the check meant for it:
- #1, #5: no check on the recordings: outside.mp4 is taken; the path only compared as text: recordings/../../outside.mp4 is taken; as text and without ..: recordings/link.mp4 is taken.
- #2: no check on the music: music from outside is taken.
- #3: the clip's file not made as a new one: taken.mp4, a link that points out, is written through.
- #4: the test compares the words of each refusal and counts the folder's files after them: none was added.
clippy with every feature is clean (GitHub, the same tree).

Not checked live: record, cut, add music and send in the clip's window with this build.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The clip editor takes only files inside the recorder's own folder, and music only from the folder OST fetches it into, by the file_inside that saving and removing a recording already use; the finished clip is always a new, owner-only file there. Anything else refuses the whole clip in words. One new test, each of its checks red without the code it is for.
<!-- SECTION:FINAL_SUMMARY:END -->
