---
id: TASK-1132
title: A refused option in an ordinary meeting's Apply is said, as Teams says it
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T03:03:00Z'
updated_date: '2026-12-28T10:56:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In an ordinary meeting (not one whose options OST set at creation), an option the options service refuses on Apply goes back to its old value in the dialog without a word: the answer's unconfirmed names are used only for a meeting whose picks OST answered. First find out what Teams shows there, by capturing its meeting options page's save handler or by refusing an option live with a policy on our test tenant; then do the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' behaviour on a refused option at Apply noted, with the Teams version it was seen on
- [ ] #2 OST names the refused option, or does what Teams does
- [ ] #3 One test with the service's single refusal, with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in the code of Teams 26334.1703.5459.7547 on 2026-12-27 and 28 (nothing refused live: no option of a test account is refused on demand). Teams has two options dialogs:
- The calendar form's (the new one): while a save is on its way every option and Apply are off, and Apply shows a spinner with "Saving ...". When the service refuses something, or the save fails, the changes stay as you made them, Apply stays on, and beside it stands one general sentence that names no option: "Something went wrong. Try again." It goes at the next change. A people picker that must name someone and is empty gets the same sentence, and the dialog goes to its section.
- The call window's side panel (the older one, also webinars' and town halls'): the service's values are shown, so a refused option goes back; nothing counts as unsaved any more; and it says the same sentence. One that names the option ("{{option}} didn't save. Your other changes were saved.") exists behind a switch that is off in Teams' defaults; its value for our tenant wasn't read.
The service refuses single options with a 417 whose options each say whether they were saved; Teams reads that as a partial change.

OST today: MeetingOptionsDialog.qml forgets the changes as soon as Apply is pressed, so a refused option goes back without a word, and a failed Apply loses every change. The meeting form is told what was refused and says it only for a meeting it made itself; the call window isn't told at all (backend_calling.rs drops the names; api::meeting_options::unconfirmed has them). A 417 counts as a save that failed.
To build, one dialog and two behaviours: opened from the calendar it keeps the changes, leaves Apply on and shows the sentence; in a call it shows the service's values and the sentence.
<!-- SECTION:NOTES:END -->
