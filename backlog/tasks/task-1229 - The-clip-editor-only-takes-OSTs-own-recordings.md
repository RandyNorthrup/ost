---
id: TASK-1229
title: The clip editor only takes OST's own recordings
status: To Do
assignee: []
created_date: '2026-12-26T23:20:00Z'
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
- [ ] #1 Every recording in an edit is taken only when it is a file inside the recorder's own folder as the file system resolves it, by the same file_inside that save_recording and remove_recorder_file use (no second check)
- [ ] #2 The music is taken only from the folder OST fetches it into, by the same check
- [ ] #3 The finished clip is written only into the recorder's own folder, never through a link already there
- [ ] #4 Anything else refuses the whole clip, in words the log and the clip's box get, and nothing is rendered
- [ ] #5 Tests: a path outside, one with .., and a link inside the folder that points out are refused, each red without the check; a normal clip still renders
<!-- AC:END -->
