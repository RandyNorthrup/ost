---
id: TASK-1271
title: >-
  Modal dialogs take the keyboard: typing under an open dialog went into the
  page below
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T04:08:00Z'
labels:
  - bug
  - accessibility
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While one of about 60 modal dialogs was open, the keyboard stayed where it was: a letter went into the field under the dialog (the message box, say, where Enter then sends it), Tab moved through the page and Esc didn't close the dialog, until you clicked into it. Qt Quick gives a Popup the keyboard only when it says `focus: true`. Dialogs that put the focus on a field of their own as they open (Create a channel, Add members and others) had the keyboard already.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every modal popup in desktop/qml says `focus: true`, and tools/lint fails for a new one without it, with no baseline
- [x] #2 With a dialog open a letter doesn't reach the field under it, Tab stays in the dialog and reaches a button that takes the focus, and the field has the focus again after closing: a test over twelve real dialogs, red without the line
- [x] #3 A dialog that puts the focus on a field of its own still ends up on that field
- [x] #4 Esc closes the dialogs whose closing rule allows it, which are all of them; those with a form are named for the live look
- [ ] #5 Looked at live: the form dialogs below opened over a half-typed message, Esc before and after typing in them, against Teams
- [x] #6 A dialog that opens with an answer, while somebody may be typing: Enter and Space press nothing in it
- [x] #7 Manage team, Members: a screen reader hears a role that can't be changed (a guest's) as its word, not as a list that opens
- [x] #8 A modal popup that opens again starts at its first place, not on the button used last, and tools/lint fails for a new one that doesn't: a test over seven kinds, a first place that is gone, a list, and 93 of the app's dialogs, red without the reset
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The rule is in tools/lint/qml_keyboard.py (`modals_without_focus`): each Popup, Dialog, Drawer or Menu, or a component made from one, that sets `modal:`. A component may leave it to its uses if every one of them says `focus: true`.

Esc: every one of these dialogs already allowed it (Qt's default closing rule, or `Popup.CloseOnEscape` written out; none is set to stay open), and it worked as soon as something in the dialog had been clicked. So nothing typed can be lost that couldn't be before: a dialog with nothing clicked in it holds nothing typed.

With a form, and no field that has the focus at the start, for the live look: Edit channel (ChannelEditDialog), Upload an image (BannerImageDialog), Register, the collection and Save this event as a template (EventsView), Email reminder (OutlookEmailReminder), the recap's styles (MeetingRecapsView), Create rooms (BreakoutTab), Microsoft Editor Settings (OutlookEditorSettings). About a tab's app (TabAboutDialog) has text only.

None of the 62 starts on a button. Six open with an answer and not under the click that asked: the last owner's notice (TeamActionDialog), Add members after a team or a private channel was made (AddMembersDialog), the notice after a code failed (JoinTeamPage), Share after publishing and an event's email (EventsView), Add to contacts (PeopleView). Enter and Space press nothing there (test_enter_presses_nothing_in_one_that_opens_by_itself; red when the notice's OK has the first focus).

Most buttons in these dialogs still take the mouse only; they become Tab stops in TASK-0857's batches. Until then Tab does nothing in such a dialog, where it moved through the page under it before.

Opening again: a popup is a focus scope and keeps the place it had when it closed, so an Enter typed as it opened pressed Delete, Leave or Remove. The background puts that right for every popup, not only modal ones (popup_start.mjs, followed by FluentSurface): as the popup shows it remembers which items have the focus of their part of it, and as the popup hides they get it back. A modal popup with another background has a PopupStart in it. What a dialog does itself in onAboutToShow or onOpened comes later and still decides. A first place that is gone, off or hidden this time (a list's row, a wizard's page) leaves the keyboard to the popup itself. A list starts at its current row, whichever that is by then: not at the one that was current the first time (a time picked in the list of times), nor at a button used in a row. The lint's rule is `modals_that_keep_their_place`. WorkflowsDialog needs its web page to be made and isn't in the test. Showing and hiding a popup with 5,000 items takes 40 ms more on the laptop, so a dialog of a few hundred a millisecond or two.

Test: desktop/tests/tst_modal_dialog_focus.qml. With the twelve dialogs as they were, the six that don't start on a field of their own fail. desktop/tests/tst_popup_start.qml, for opening again: without the reset in FluentSurface 87 of its 112 cases fail, without PopupStart's 6.

- Built so far: #1 to #4 and #6 to #8 whole; #5, the look beside Teams, is open.
<!-- SECTION:NOTES:END -->
