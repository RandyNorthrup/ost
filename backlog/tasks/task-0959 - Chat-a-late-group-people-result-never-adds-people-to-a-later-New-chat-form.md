---
id: TASK-0959
title: 'Chat: a late group-people result never adds people to a later New chat form'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-22T01:10:00Z'
updated_date: '2026-12-27T00:52:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. NewChat.qml: any successful group-people result is added to the To: line while the form is visible (also ones AddMembersDialog asked for), and pendingTag isn't cleared by reset(), so a late result can add people to a later form. Low risk.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Only the result for this form's own request adds people; reset() clears the tag
- [x] #2 Test with a late result after reset
- [ ] #3 Seen live: a tag picked in To:, the form started over at once, and nobody joins the new form
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A test that answers a group's or a tag's fetch after the form was started over
2. The form keeps what it asked for and takes those answers only; reset clears it
3. The backend tells a group's people again when they are the same
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: NewChat.qml keeps the groups and tags it asked for (operation, channel and id) and adds the people of those answers only. Starting the form over clears them, and so does showing a refused message, whose people a late group joined too. Several picked at once all come; before, a second tag took the first one's place. In desktop/src/backend.rs a group's answer is told again though it is the same as the last: else the same group picked in the next form would get none.

AC #2: desktop/tests/tst_new_chat_group_people.qml, 7 tests. On main's file 5 fail: a late group (`[Ana,Bo]` for `[]`), a late tag, a late group beside a refused message's people, a group asked for in Add members, and one of several picked at once lost. With the fix all pass, here and on GitHub's Qt 6.10 (run 52022331182, all QML tests). Rust tests: 6095 passed (run 52019646607), a_group_picked_again_is_answered_again among them.

Not checked live in OST.

Live look (with the compose slot):
1. Ctrl+N, type a group's or tag's name in To: and pick it, at once open another chat, then Ctrl+N again: To: stays empty, also some seconds later.
2. Pick the same group again: its people join, once each.

Built so far: The people of a group or tag picked in New chat's To: join only the form that asked for them, not one started over, a refused message's or another form.
Open: the live look.
<!-- SECTION:NOTES:END -->
