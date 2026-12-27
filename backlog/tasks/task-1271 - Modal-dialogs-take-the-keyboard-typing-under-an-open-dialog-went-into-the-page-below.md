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
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The rule is in tools/lint/qml_keyboard.py (`modals_without_focus`): each Popup, Dialog, Drawer or Menu, or a component made from one, that sets `modal:`. A component may leave it to its uses if every one of them says `focus: true`.

Esc: every one of these dialogs already allowed it (Qt's default closing rule, or `Popup.CloseOnEscape` written out; none is set to stay open), and it worked as soon as something in the dialog had been clicked. So nothing typed can be lost that couldn't be before: a dialog with nothing clicked in it holds nothing typed.

With a form, and no field that has the focus at the start, for the live look: Edit channel (ChannelEditDialog), Upload an image (BannerImageDialog), Register, the collection and Save this event as a template (EventsView), Email reminder (OutlookEmailReminder), the recap's styles (MeetingRecapsView), Create rooms (BreakoutTab), New folder (CloudPicker), Microsoft Editor Settings (OutlookEditorSettings). About a tab's app (TabAboutDialog) has text only.

Most buttons in these dialogs still take the mouse only; they become Tab stops in TASK-0857's batches. Until then Tab does nothing in such a dialog, where it moved through the page under it before.

Test: desktop/tests/tst_modal_dialog_focus.qml. With the twelve dialogs as they were, the six that don't start on a field of their own fail.
<!-- SECTION:NOTES:END -->
