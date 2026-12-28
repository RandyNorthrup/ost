---
id: TASK-1240
title: 'Teams: a tag whose people can''t be read says so'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T01:30:00Z'
updated_date: '2026-12-27T01:43:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Manage team > Tags: when the fetch of a tag's people fails, OST says nothing. After Chat with group nothing happens, and the tag's page stays empty under "Members (n)". Teams (26334's code) opens a dialog with one sentence and OK after Chat with group, and in place of the tag's page an error page with All tags, a picture, a sentence and Try again. A tag that was deleted meanwhile and one you have no access to have sentences of their own. Found while fixing TASK-0963.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Chat with group: a failed fetch opens a dialog with Teams' sentence and OK, another sentence for a tag that is gone
- [x] #2 The tag's page: a failed fetch shows an error page with All tags and Try again; a tag that is gone and one without access have their sentences
- [x] #3 Tests for both, red without the fix
- [ ] #4 Seen live beside Teams: the dialog and the tag's page when the people can't be read
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Take the texts, the dialog and the error page from Teams 26334's code. 2. TagsView.qml: why the open tag's people weren't read, the error page in the page's place, a dialog for Chat with group. 3. Tests with the errors as the backend words them, and a Rust test that the words come through.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From Teams 26334's code (peopleTargeting, module 566065), not measured on a screen:
- Chat with group: a dialog of one sentence and OK, 600 wide, no title. Any failure: "We can't get the member list right now."; a 404: "This tag was deleted since the last time you searched for it."
- The tag's page: All tags, a 200 picture, the sentence, Try again. A 403 and a 404 that says the tag isn't found or is deleted have their sentences; the latter has no Try again, and All tags reads the list again.

Red without the fix (desktop/tests/tst_tags_view_failed.qml): 15 of its 17 cases, "a dialog with OK" (line 93) and the sentences (line 132). Drill: every error told as the first sentence turns the 5 cases of the other two red. Rust: a_tags_failure_keeps_the_services_words.

Beside it, not changed: a tag that can't be deleted or restored is told in a toast; Teams' code uses the same dialog for both.

Built so far: the dialog, the error page, the texts' Teams ids, the tests.
Open: the live look. A failure has to be made for it: a tag deleted in Teams while OST still shows the list gives the 404 texts; for the others the service has to refuse.
<!-- SECTION:NOTES:END -->
