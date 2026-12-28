---
id: TASK-1253
title: 'Channels: Retry and Cancel beside "Failed to delete.", as Teams'
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T02:40:00Z'
updated_date: '2026-12-28T08:18:00Z'
labels:
  - channels
  - messaging
dependencies: []
references:
  - desktop/qml/DeleteFailedNotice.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-1166 a channel post or reply whose delete the service refuses says "Failed to delete." beside its time. Teams 26334 offers two buttons with it; in OST a person has to find Delete in the menu again, and nothing takes the text away except a delete that succeeds.

Read from Teams' code (hashed-assets 70380, 299105 and the worker's resolver), not seen live:
- Retry (data-tid message-failed-retry) asks for the delete again. Cancel (message-failed-cancel) asks nothing of the service: it takes the failed mark off Teams' own copy of the message, so the text goes in every view, and a screen reader hears "Canceled delete" (messaging:message_cancel_delete). (message_cancel_delete_failure is for that local step; OST's can't fail.)
- A reply has them in its header row, at the row's far end, after Edited and the saved mark: two small transparent icon buttons in the error color (Retry named messaging:messages_retryText; Teams' Cancel has no name there, OST's is called Cancel).
- A post has them in its own action bar under the post, in place of what the bar holds else: 48 tall, a hairline on top, medium transparent buttons with icon and word.
- Under the pointer they take the brand color and the filled icon; the post's Retry stays red.
- A targeted post (visible to one person only) gets the text without the buttons. OST doesn't know which posts are targeted, so nothing is done for it here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A reply whose delete was refused has Retry and Cancel on its name line, a post where Teams draws them
- [x] #2 Retry asks the service again; Cancel takes the text away and leaves the message as it was
- [x] #3 Both work from the keyboard and have names for a screen reader
- [x] #4 A test per button, each red without its action
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
DeleteFailedButtons.qml in two forms: icons at the end of a reply's header line, words in a bar under a post; used in the channel, a thread's own window and Discover. Retry is the delete again. Cancel is ChatBackend.cancel_delete, which forgets a delete kept over a quit and then dropped (TASK-1204, user_actions::forget_failed_delete) and answers with delete_canceled; every view that shows the message hears it, so the text goes in all of them, and Cancel says "Canceled delete" to a screen reader. In a narrow window a reply's icons keep off Edited and the saved mark. Places and actions are read from Teams 26334's code, not seen in a running Teams. Tests: desktop/tests/tst_delete_failed_notice.qml (Retry, Cancel and the keyboard for a post, a reply and a grouped reply in three views, the narrow windows, a key pressed while the buttons are gone); five drills were red. A dropped delete has the buttons, a dropped edit has none (the same test; user_actions_left_tests.rs for the list). cancel_delete itself has no test of its own, and no refusal by the real service was seen.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
"Failed to delete." beside a channel post or reply has Retry and Cancel, as Teams: Retry asks the service again, Cancel takes the text away in every view and leaves the message as it was.
<!-- SECTION:FINAL_SUMMARY:END -->
