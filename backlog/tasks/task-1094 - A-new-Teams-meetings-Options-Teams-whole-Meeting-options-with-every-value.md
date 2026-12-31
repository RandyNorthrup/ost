---
id: TASK-1094
title: 'A new Teams meeting''s Options: Teams'' whole Meeting options, with every value'
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T11:32:00Z'
updated_date: '2026-12-31T04:25:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334, measured 2026-12-24 on testpc1 (test account 1), New ▸ Event:
- The form is Outlook's hosted one. Turning on "Microsoft Teams meeting" makes the online meeting at once (OWA graphql createOnlineMeeting), before Save.
- Its options are readable about 1.2 s after that create: GET .../beta/meetings/v1/options/<tenant>/<organizer>/<thread>/0/0 answers 200, no 404.
- The Options button next to the toggle opens the whole Meeting options dialog (Meeting access, Advanced protection, Roles, Production tools, Participation, Recording and transcription, Copilot and other AI, Accessibility) showing the meeting's real values (this tenant: lobby People in my org and guests, recording Off). There is no separate More options link.
- Apply POSTs every option with the changes (AutoAdmittedUsers OrganizerOnly; AutoRecordAndTranscribeMode AutoRecordingAndTranscription for Record and transcribe) and the answer has success true and a success per option.
- Save is OWA CreateCalendarEvent; no options request follows it.
- Discarding the form leaves the online meeting made by the toggle (Teams's own behaviour), with no calendar item.
- Teams' lists: Who can bypass the lobby? has six values (Everyone; People in my org, trusted orgs, and guests = EveryoneInSameAndFederatedCompany; People in my org and guests; People in my org; People who were invited; Only organizers and co-organizers). Record and transcribe automatically has four (Record and transcribe = AutoRecordingAndTranscription; Transcribe only = AutoTranscriptionOnly; Record only = AutoRecordingOnly; Off).
OST's new-meeting pane offers two of the options with fewer values, and no way to the rest before the meeting exists.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The new meeting's lobby list offers Teams' six values and the recording list Teams' four, each set on the meeting as the value Teams sends
- [x] #2 A new Teams meeting's form can open the whole Meeting options with the meeting's real values, as Teams' Options does
- [x] #3 A value the person did not pick is neither shown as the meeting's nor sent; what a discarded form leaves behind is decided and written down
- [x] #4 Tests: each value's mapping, and the options dialog opening on values read from the meeting; each with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The lobby value name is proven against the service (2026-12-26 03:03 UTC, OST main 3e65df624 as ost-test1, ~/.cache/ost-agents/callbar/bpath/out-0300): calendarAction("setEventOptions", {id, joinUrl, changes: {AutoAdmittedUsers: "OrganizerOnly"}}) on a meeting made by backend.createEvent with no guests: before EveryoneInCompany, applied [AutoAdmittedUsers], none unconfirmed, eventOptions read back OrganizerOnly (41 options).

Read in the code of Teams 26334.1703.5459.7547 on 2026-12-27 (file and character position; nothing tried live).
- Who can bypass the lobby? (AutoAdmittedUsers), all six: Everyone = Everyone; People in my org, trusted orgs, and guests = EveryoneInSameAndFederatedCompany; People in my org and guests = EveryoneInCompany; People in my org = EveryoneInCompanyExcludingGuests; People who were invited = InvitedUsers; Only organizers and co-organizers = OrganizerOnly. (events-scheduling-form-c4f8ade637c31c7e.js, 429148; the English words by the text map, namespace virtualEvents.)
- Record and transcribe automatically (AutoRecordAndTranscribeMode), all four values: AutoRecordingAndTranscription, AutoTranscriptionOnly, AutoRecordingOnly, Off. (653022-52a0eaccdf2ab7f5.js, 56340.)
- OST at main 70a4378c9: the new meeting's pane lacks the value for trusted orgs (new_meeting_options.mjs, MeetingForm.qml) and offers only On and Off for recording; the options dialog knows all six lobby values but has no words for AutoRecordingOnly (MeetingOptionsDialog.qml). What is left of #1 is those three places.

AC #1, cloud run 2026-12-27: the pane's lists have Teams' six and four values, and each pick sends Teams' value (desktop/tests/tst_new_meeting_options.qml, new_meeting_options.test.mjs). Four broken-on-purpose changes, each red in those tests only. The dialog has words for a meeting set to Record only now. The values are from the code of Teams 26334; of them only OrganizerOnly has been set on a real meeting (first note).

Built so far: the lobby list has Teams' six values and the recording list its four, each sent as Teams' value (#1). Open: #2 to #4, a new meeting's form opening the whole Meeting options.

Checked live on 2026-12-28 09:53-09:58 UTC (OST on testpc2 with this branch's build, OST Test 2, nobody invited), all six legs as predicted:
- More options in a new, unsent Teams meeting made the meeting and opened the whole Meeting options with its real values: 41 options read, lobby People in my org and guests, recording Off.
- Apply before any event: lobby Only organizers and co-organizers and chat off, both confirmed by the service, nothing unconfirmed; the pane showed the new lobby.
- Transcribe only picked in the pane first, then More options: the dialog showed it, and the service had taken it.
- Save booked that same meeting (its link is the event's, 0 invited), and the event's options read afterwards were the ones set before Save.
- A form left after More options put nothing in the calendar.
What a form left like that leaves behind: a meeting nobody was invited to and no calendar shows. OST doesn't delete it, as Teams doesn't (docs/spec/calendar.md, "Meeting options before Send").
After Codex's review of #1281 (2026-12-31):
- A pick in the pane made while an earlier one is still being set is set too, before the dialog opens, and goes with the Save; before, the earlier answer took it away.
- "Organization default", offered again for a channel or another calendar, takes away what had been applied.
- The dialog's Apply takes the place of the pane's pick for that option.
- A Save with no clear answer, then More options: the next Save is a new create that books the meeting made then, with a TransactionId of its own, so nothing had to change; a test holds it.
Four deliberate breaks of these each failed the tests named before the run.
Tests: tst_new_meeting_more_options.qml (19) and tst_new_meeting_options.qml, new_meeting_options.test.mjs, a Rust test for a failed answer. Eleven deliberate breaks for #2 and #3 and three for #1 each failed the tests named for them.

After Codex's second review of #1281 (2026-12-31):
- People chosen in the dialog (co-organizers, presenters, producers) go along to a channel's or another calendar's meeting. A people option's value is in selectedPeople; it was looked for in currentValue, in the form and where a made meeting's options are set and confirmed.
- What Apply sends stays to be set until the meeting has it: a Save before the answer, or after one that failed or refused it, sends it.
- The dialog's people pickers offer the attendees the form names, resolved by mail as a call's attendee list is. Read in Teams 26334's code: its dialog asks the form for its invitees and keeps those with an MRI, a sign-in name and an object id; co-organizers are never from another organization.
Not tried live: a co-organizer or presenter set before they are invited. If the service refuses one, it counts as not set and goes with the Save.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new Teams meeting's form in OST has More options: it makes the meeting, sets what the Options pane has picked, and opens the whole Meeting options with the meeting's real values, before the event is sent. Save books that meeting. The pane's lobby list has Teams' six values and its recording list Teams' four. Checked live as OST Test 2 on 2026-12-28, six of six legs. A form left after More options leaves an unbooked meeting behind, as Teams' form does.
<!-- SECTION:FINAL_SUMMARY:END -->
