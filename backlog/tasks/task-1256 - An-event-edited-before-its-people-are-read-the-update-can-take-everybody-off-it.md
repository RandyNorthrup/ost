---
id: TASK-1256
title: >-
  An event edited before its people are read: the update can take everybody off
  it
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T02:54:00Z'
updated_date: '2026-12-27T03:10:00Z'
labels:
  - calendar
  - personal
  - bug
dependencies:
  - TASK-1214
references:
  - desktop/qml/MeetingForm.qml
  - desktop/qml/PersonalEventPage.qml
  - src/api/calendar.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Some events are listed without their people: your own channel meeting in its team's calendar, and every event of a personal account. The form opens at once and takes the people from the event's detail, which arrives a moment later. An edit in between went wrong in both forms:

- **Channel meeting** (MeetingForm.qml): once anything had been changed, the arriving people were ignored. The form then sent an empty list, and the update kept only the organizer, the team and the rooms. Changing the title, or dragging the tile and choosing Edit (which changes the time as the page opens), and then Send update was enough to take everybody off. So was sending before the detail was in, or when it couldn't be read.
- **Personal account** (PersonalEventPage.qml): Edit on the event's card always starts the form before the detail is in, and the form then showed no invitees. An untouched save kept them, but adding one person who was invited already took all the others off. Taking the last person off had no effect.

An event of your own work calendar is listed with its people; its update gets the same rule all the same.

Read in the code and shown by tests; not yet seen in a live meeting.

Now the form says whether it holds the event's people (`attendeesKnown`). If it doesn't, the update reads them from the event and keeps them all, as they were invited, beside those added in the form. If they can't be read, nothing is sent and the form says so. When they arrive in an edited form, only the people are filled in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A form that doesn't hold the event's people, or doesn't say, takes nobody off: channel meeting, your own calendar, the middle tier's meeting update and a personal event keep everyone as required, optional or room, beside the ones added
- [x] #2 When the event's people can't be read for such an update, nothing is sent and the form shows the error; a whole personal event without a list of people counts as one with nobody invited
- [x] #3 People who arrive in an edited form are filled in beside the ones added, once each; no other edited field changes, and somebody taken off after that stays off
- [x] #4 Somebody taken off in the form comes off the event, the last one too; an empty list takes nobody off unless the form says that you took the last one off
- [x] #5 A meeting whose only attendee is its organizer can be changed, and the organizer is never sent as somebody invited
- [x] #6 A test for each, for both forms: title changed and then the detail arrives, sent before it arrives, detail unreadable; each red without its change
- [ ] #7 Seen live with two test accounts, read back before and after: the title of an own channel meeting changed before its detail is in, and the other person still invited
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Engine: `with_own_people` in src/api/calendar.rs is the one place. Every update that sends people is built from the form it returns, and it holds the check of #4: a form that holds nobody and doesn't say that you emptied it counts as one that doesn't hold the people. The organizer is taken out of the event's people by the address the event itself gives, which needn't be the one you sign in with. The four that call it: `update_team_meeting`, `update_event_request_if` (Outlook), `update_meeting` and `personal_update_body`. `attendeesKnown` and `attendeesCleared` are false when a caller doesn't name them. A person the event names without an address (or, in a personal account, without an MRI) can't be named back in an update, so an update that would need to is refused as unread. So is one of an event whose answer has no list of people at all, with one exception: a personal account's event that is whole but for that field (its id, start and end are there) counts as one with nobody invited. Every recorded one has invitees (docs/research/personal-accounts-protocol.md), so whether the middle tier leaves the field out then isn't known; Teams 26334 reads a missing list as an empty one wherever its calendar uses it, the event form too. The log says so when it happens.

Who sends an event's people, and what each does:

| Caller | People it sends |
| --- | --- |
| MeetingForm, Save or Send update of an event that exists | the form's, with `attendeesKnown`; through Outlook, for a channel meeting through its team's calendar, or through the middle tier when that has no iCalUId |
| A tile dragged or resized (CalendarView.moveEvent) | with people or in a channel: opens MeetingForm, as above; else only the times, no people |
| PersonalEventPage, Save | the form's, with `attendeesKnown` |
| A new meeting's Save when an earlier try made it already (`schedule`) | the form's; a new form holds its people from the start |
| New event, `create_event` | a new event's own; nothing to lose |
| Show as, category, reminder, privacy (`patch_event`) | work: none, the patch names only its field. Personal: the event's as just read, put back whole |
| `update_event` (title and time) | none; the list is taken out of the patch |
| Accept, Tentative, Decline, Propose new time | none, only your answer |
| Forward | only the people it is forwarded to |
| Cancel, series or occurrence | none |
| Series, one occurrence, this and following | as MeetingForm's update; "this and following" never sends people |
| Webinar and town hall, Save changes | the form's, which opens only with the event as read |
| teams-cli | sends no calendar update |

Tests: src/api/calendar_people_net_tests.rs (what goes out, for each of the four), desktop/tests/tst_calendar_late_people.qml (channel meeting, the drag) and tst_personal_event_late_details.qml.

Taken out one at a time in the two forms, each turns red its own tests and no others: the merge of late people in an edited form, `attendeesKnown`, `attendeesCleared`, the merge without doubles, "later details don't refill", the hand-over in CalendarView, and "no list named is not an empty list".

Known limit, as before: in Outlook's update a person whose address isn't a mail address can't be named, so one comes off when the form changes the list of an event it does hold.

- Built so far (#1117): #1 to #6 whole, each test red without its change; #7, the look with two test accounts, is open.
<!-- SECTION:NOTES:END -->
