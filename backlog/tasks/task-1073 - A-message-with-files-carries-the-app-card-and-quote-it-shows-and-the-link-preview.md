---
id: TASK-1073
title: >-
  An app card or link preview goes with its own message: with files, with no
  text, never on a later one
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-24T06:27:00Z'
updated_date: '2026-12-26T05:38:00Z'
labels:
  - compose
  - files
  - 0.6.5
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f). F1 and F10 confirmed in the code (coordinator; F10 also read by test-infra); F4 a code trace. F1: an app's card from Actions and apps with no text: finish_rich returns None when the html is empty and there is no Loop, without checking the app card (desktop/src/backend_chat.rs:1818-1822; send_rich_as :13325-13329); ComposeSend.go has already returned "", so the box clears; the pop-out sends nothing either (ComposeSend.qml:127). The card is never posted. F4: a link preview or app card shown beside local files (ComposeBox.qml:512, :538 hide them only for cloud files or a clip) goes down the files path, which takes neither (ComposeSend.qml:48; take_files_compose backend_chat.rs:1696-1709; send_chat_window_files :8518-8530); reply boxes drop them too (ComposeBox.qml:2750-2753). F10: ComposeSend.go sets next_url_preview and next_app_card before every path (ComposeSend.qml:117-118); the files paths leave them, and they are cleared only when the main window opens a chat (backend_chat.rs:7524-7526), so the main window's next rich send (a smart reply, a card button reply) takes them through take_compose (:1685-1687): from a pop-out, chat X's preview or card lands on a message in chat Y; in the same chat, on the wrong message.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An app's card with no text is posted, in the main box, the post composer, the in-call pane and a pop-out; the box clears only once it went
- [ ] #2 An app card or link preview shown beside local files goes with the message (main box, pop-out, thread reply), or is not shown
- [ ] #3 A preview or card set for one send is taken by that send or cleared; it never goes with a later message or into another chat
- [ ] #4 Tests for each, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (compose, branch local-065-send on b3663b65a, not pushed; after the coordinator's review; tests written, QML drills red, Rust drills and GitHub runs pending, 2026-12-24): F1 52e3aa8d4, F4 and F10 652314118.

2026-12-25 check: the code is on main and released: 1178dabce (an app's card with no text is sent), 3e778a2bf (a preview or card only with its own message), b5a100c78 (test guard), Released in v0.6.5 (#939, merged into main by #960). Criteria not ticked: the per-path tests and drill verdicts are not recorded here yet (the note of 2026-12-24 says the Rust drills and GitHub runs were pending).

State check 2026-12-26 (main babc5d5f7): no criterion ticked, In Progress is right. The drill results of 2026-12-24 (drill-verdict, the 0.6.5 send branch merged by #939) prove part of #1 only: the main box's card alone (f1-card-alone RED at an_apps_card_with_no_text_goes; QML test_an_apps_card_alone_goes red without the fix). The post composer, the in-call pane and the pop-out paths aren't shown by a drill. #2 and #3 have QML tests on main (test_beside_files_the_box_shows_only_what_can_go, test_an_apps_card_beside_files_is_refused_and_kept, test_what_a_send_didnt_take_is_cleared_after_it, test_a_clip_refused_at_its_send_leaves_nothing_set), but no drill verdict of them is recorded, so they can't be judged from notes and code; the clip reply's card drill (fx2-clip-reply-card) was GREEN, not caught. Missing: a drill per path and per test.
<!-- SECTION:NOTES:END -->
