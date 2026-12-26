---
id: TASK-1078
title: A picture pasted beside a recorded clip is uploaded, or the box refuses it
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-24T06:36:00Z'
updated_date: '2026-12-26T05:38:00Z'
labels:
  - compose
  - clips
  - 0.6.5
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f; a code trace, not yet reproduced). In the main box, paste and the fun picker have no clip guard (ComposeBox.qml:2172, :2184), and plan() sends the box's media with the clip (ComposeSend.qml:47, :144). send_with_clip and send_clip build the HTML straight from the media (backend_chat.rs:4856-4866, 4892-4931; clip_send_html 2136-2143) without upload_compose_pictures, and set compose.ams_refs to the clip's id only (:4918). A pasted picture goes as an empty img, or Teams refuses the message; a live send is needed to tell which. GIFs, stickers and emoji have URLs and are fine.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured: what a clip message with a pasted picture does today (one live send, recorded)
- [ ] #2 A pasted picture beside a clip is uploaded and arrives, or the box refuses the mix with a word and keeps everything
- [ ] #3 A test, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (compose, branch local-065-send on b3663b65a, not pushed; after the coordinator's review; tests written, QML drills red, Rust drills and GitHub runs pending, 2026-12-24): 1acfab984.

2026-12-25 check: c26d977f2 (a clip message uploads its pasted pictures first; a failure goes back with the clip) is on main, Released in v0.6.5 (#939, merged into main by #960). Not ticked: #1 (the live send measured before the fix) is not recorded; #3's red drill is not recorded here.

State check 2026-12-26 (main babc5d5f7): no criterion ticked, In Progress is right. #1: no live send was measured before the fix. #2 and #3: c26d977f2 is on main with tests, but its drill f8-no-upload (the upload taken out) was GREEN, not caught, on 2026-12-24; only f8-refs (the pictures' references) was RED, at a_clips_pasted_picture_not_uploaded_goes_empty. Missing: a test that catches the upload, as TASK-1077 #5 asks for the clip message, and one live send.
<!-- SECTION:NOTES:END -->
