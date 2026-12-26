---
id: TASK-0988
title: An edit in progress is kept with its chat (main)
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-22T12:29:00Z'
updated_date: '2026-12-26T05:38:00Z'
labels:
  - compose
  - main
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Opening another chat closes an edit in progress and keeps nothing (0.6.0 to 0.6.2). The 0.6.2 attempt (caa1c107e, reverted from #870 by 41656b3d0) passed its unit tests (ComposeBox.editKeep/editRestore, KeptBoxes.stamp/editBackFor), but in the real conversation --box-options-test on fb5dd57b1 showed the edit box reopened with the message as sent, not the edit as left, and no notice when the message changed elsewhere meanwhile.

Start from caa1c107e and cf6172f25 (the wider stamp: edit time, delivery option, subject, who can reply, files, clips); find why Conversation.editBackInto does not restore when the edit box opens again (likely the editBack/editingId order in arriveBox versus the edit box Component.onCompleted).

Teams 26334 saves a post edit as its editor closes (saveDraftIfEditing on unmount, in sessionStorage).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 --box-options-test check "A edit back" passes: back in A, the edit box holds the edit as left (text and delivery option)
- [ ] #2 --box-options-test check "A edit after it changed elsewhere" passes: the newer message is shown and the box says it changed while you were away
- [ ] #3 BOXOPT verdict ok on the final head, with the edit steps restored in the harness
- [ ] #4 Unit tests and red drills from caa1c107e brought back (edit kept, what cannot be kept is said, not over a newer or deleted message)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Harness bo9 (0.6.2 base, be233173c), 2026-12-22: every BOXOPT step passes except "A edit after it changed elsewhere". When the edit box is made again, it takes the open box's edit and banner (editKeep) but doesn't compare the edit's base stamp with the message as it now is. So an edit of a message changed on another device meanwhile comes back over the newer text with no banner. To fix in the rebase onto main: after editRestore from the open box, run the same stamp check editBackInto does.

Built so far: branch parked/task-0988-kept-edit (in ~/coding/ost), three commits on main of 2026-12-22: the kept edit in progress brought back (revert of its removal from 0.6.2), an open edit handed to its rebuilt edit box, the edit box made again takes the open box's edit. Missing: a rebase onto today's main, the --box-options-test edit steps and their BOXOPT verdict, the unit tests and drills of #4. Found again 2026-12-25: an edit in progress in a chat's own window is kept nowhere when the window closes.

State check 2026-12-26 (main babc5d5f7): none of this task's code is on main (it is on parked/task-0988-kept-edit, the 0.6.2 attempt reverted by 41656b3d0), so no criterion can be proven yet; In Progress is right. Missing as above: the rebase, the BOXOPT edit steps and verdict, the unit tests and drills.
<!-- SECTION:NOTES:END -->
