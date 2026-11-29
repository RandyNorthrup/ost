---
id: TASK-0384
title: Channel meeting page fields and RSVP as Teams
status: Done
assignee:
  - '@tcmS'
created_date: '2026-11-28T07:52:00Z'
updated_date: '2026-11-29T23:56:00Z'
labels:
  - desktop
  - channels
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen side by side for TASK-0381 (Teams desktop on testpc1 as ost-test1 and testpc2 as OST Test 2, 2026-11-27; "Design review" in OST Test Team ▸ General). The command bars match now; the rest of the channel meeting page still differs:
- Organizer page: Teams shows "Optional:" as a label before the chips in one box under "Add required attendees"; OST shows a separate tall box. Teams keeps "Microsoft Teams Meeting" as a location chip (Unknown); OST shows an empty "Add location". Teams' tabs are Chat, Details, Scheduling Assistant, Recap, Attendance, +3; OST's are Chat, Details, Scheduling Assistant.
- Read-only (team calendar) page: OST writes "OST Test 1" in the attendee field; Teams shows no attendee field there. Teams' Tracking lists "OST Test 1 Organizer" then "Optional / OST Test 2 Accepted".
- Invitation of a channel meeting (in your calendar): Teams answers with one "Accepted ▾" menu button; OST shows Accept, Tentative, Decline, Follow and RSVP with note.
- The organizer form doesn't list rooms (resources); a channel meeting update keeps them, but there is no way to remove one from OST.
Built so far: TASK-0381 made the organizer page editable, the bars as Teams (Cancel meeting | Copy link, Show as greyed; Add to calendar | Copy link, Forward, Show as).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The organizer page's attendee box, location and tabs match Teams desktop
- [x] #2 The team-calendar page shows no attendee field, as Teams
- [x] #3 A channel meeting invitation answers with Teams' single response menu
- [x] #4 Rooms on a channel meeting show and can be removed as in Teams
- [x] #5 The organizer page's + (Add a tab) after the tabs works as Teams'
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams desktop (winpc over CDP, read-only): the organizer page of "Design review" (OST Test Team ▸ General): Optional box, location chips, tabs, Tracking; Teams' calv2 bundle for the RSVP button/callout, Tracking groups and room handling.
2. MeetingForm: "Optional:" label box; location chips (each place, MTM kept, rooms with free/busy, ✕ removes); tabs Chat…Q&A with +N overflow and their pages; Teams' Tracking (organizer from SkypeTeamsProperties uid, Required / Optional / Rooms, answers coloured); no attendee field on the team-calendar page; one RSVP ▾ menu + RSVP callout on a channel invitation.
3. Backend: form sends locations + rooms; team_event_changes rebuilds meetingLocations from the chips (keeping loaded entries) and drops a removed room's Resource attendee; event_detail resolves the channel meeting's organizer; breakout tab takes a channel meeting's post.
4. Unit tests; harness flags (--remove-place, --rsvp-open, --page-tab) on --channel-meeting-page-test.
5. Live: record the meeting's state; book OST Test Room on it (middle tier, as Teams' form would), check Teams and OST show it, remove it from OST, check; OST Test 2's invitation page; restore the meeting exactly and delete OST Test 2's re-sent copies.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams reference (winpc, ost-test1, CDP read-only, 2026-11-29): organizer page tabs Chat, Details, Scheduling Assistant, Recap, Attendance, Meeting Whiteboard, Breakout rooms, Q&A, + (Add a tab); Optional box = "Optional:" label then chips, no hint; each place a chip (32 tall, pin, name 12, "Unknown" 10/600, ✕ 30), a booked room its own chip (conference-room glyph, its free/busy) on the first name that matches; Tracking: organizer (the uid person), line, required (no heading), "Optional", "Rooms", answers under names (Accepted #237B4B, No response #616161). RSVP button/callout read from Teams' calv2 bundle (calv2-sf-rsvp, rsvp-with-message CSS).
- Baseline before live updates: team event location "Microsoft Teams Meeting; OST Test Room; Microsoft Teams Meeting; OST Test Room" with 3 Default meetingLocations (left by an earlier update), attendees OST Test 2 (Optional, Accepted), the team (Organizer), OST Test 1 (Accepted); no room booked; OST Test 1's copy id …eQ2inAAA= accepted; OST Test 2 had no copy; the room free 20:00-24:00 UTC.
- Lesson: the middle tier's team-event PUT reads startTime/endTime as wall-clock in eventTimeZone. A body taken from its GET (times "+00:00", eventTimeZone PacificSt) moves the meeting 8 h; OST's update always sends the form's local times, so it is not affected. My first manual room booking did move it (22:00Z to 06:00Z) for about 2 minutes; put back at once.

- Teams desktop on testpc2 as OST Test 2 (2026-11-29, driven by UIA): Calendar ▸ View event on a channel meeting in your calendar opens Outlook's reading form like any invitation; unanswered: Accept, Decline, Follow, RSVP with note, Propose new time, ▾ (Tentative); answered (accepted in Teams as OST Test 2): one "✓ Accepted ▾" (112 wide) whose menu is Decline, Follow, Tentative, RSVP with note, Propose new time, and the bar ends Print, Save as .ics (no ···). The channel's View meetings opens the team-calendar page (Add to calendar | Copy link, Forward, Show as) even with a copy in your calendar: tabs Chat, Details, Recap, Meeting Whiteboard, Q&A; no attendee field; Tracking OST Test 1 Organizer, Optional, Rooms. So AC #3's "single response menu" is Outlook's answered state; the calv2 RSVP callout isn't reached.
- Teams desktop (winpc, ost-test1) with OST Test Room booked: the room is a chip with the conference-room glyph and its free/busy, on the first "OST Test Room" of the place; the other names stay plain chips; Tracking adds "Rooms" (OST Test Room, Accepted). Teams shows the room "Free" for the meeting's own slot (its chip status asks for a shifted window); OST shows the room's free/busy for the slot (Busy, as it is booked by this meeting).
- Found while testing: CalendarView's submit copied only known fields, so the chips never reached the backend (the place changed, the room stayed). Fixed: locations and rooms are passed on.
- linuxlt's default profile (ost-test1) lost its keyring tokens at about 11:17 (not by this task's runs as far as the logs show); signed ost-test1 back in with ost-signin.

- Live (linuxlt, harness --channel-meeting-page-test, test accounts): organizer page as ost-test1 matches Teams' (tabs, Optional: box, 5 place chips with the room's on the first OST Test Room, Tracking Organizer / Optional / Rooms). Removing the room's chip and sending the update took OST Test Room off the meeting (no Resource attendee, the room free again at 22:00Z); Teams desktop on winpc then showed the same chips and no Rooms. OST Test 2's invitation opened in Outlook's reading form with "Accepted ▾" and the menu Decline, Follow, Tentative, RSVP with note, Propose new time, as Teams. With its copy deleted, the team-calendar page had no attendee field, tabs Chat, Details, Recap, Meeting Whiteboard, Q&A, Tracking OST Test 1 Organizer / Optional OST Test 2. Recap and Attendance tabs open in the page (Attendance with Teams' no-data picture and text).
- The middle tier's places: when an update changes `location` it makes one place of the new text; when `location` is unchanged it puts the places sent before the ones it has. That is how the meeting's doubled place came about. The restore used it (two updates) to get the three original entries back.
- Restored and checked against the baseline: the team event's subject, times, location, meetingLocations (all three entries), body, attendees and answers (OST Test 2 Optional Accepted, OST Test 1 Accepted, the team) are the same; OST Test 1's copy is the same id (…eQ2inAAA=), accepted, not cancelled; OST Test 2's re-sent copy was deleted (only the 11 AM meeting remains, notResponded, as before); OST Test Room is free again. OST Test 2 accepted once in Teams on testpc2 to see the answered form (its answer was Accepted in the baseline too).
- Not done: Teams' "+" (Add a tab) after the tabs; Q&A, Meeting Whiteboard and Breakout rooms tab pages weren't opened live; Teams shows a booked room's chip as "Free" (it asks free/busy for a shifted window) where OST shows Busy.

- AC #5 (split out of #1, left open): Teams' + after the tabs opens its meeting "Add a tab" app picker (Search for apps, Word, Whiteboard, Polly, Polls, See all; Add a new app; Close / Get more apps; winpc 2026-11-29, closed without adding). OST's page has no +: which thread a channel meeting's tab goes to (the channel post's meeting, or the channel) wasn't worked out, and adding one to try it would change the test team.

- PR #95. Final harness build: OST Test 2's team page (no attendee field, the place as text, tabs Chat, Details, Recap, Meeting Whiteboard, Q&A) and ost-test1's Attendance tab (Teams' no-data picture and text) checked. Task stays In Progress for AC #5.

- Codex review (PR #95), all fixed and resolved: rooms stay booked until the page knows them (and a chip removed meanwhile stays removed); Q&A and Whiteboard rebuild their address per meeting; chips keep clear of the Online meeting switch; the meeting board's lookup and save carry the channel post id; Whiteboard waits for the organizer; channel Breakout rooms people include the meeting's invitees. CI green; Codex has no findings on a5b94a3e.

- TASK-0392 (tcmS) picks up AC #5; see that task for the research and the live check.

- AC #5 done in TASK-0392 (tcmS): "+" on the organizer page opens Teams' Add an app picker for the meeting and adds the tab on the meeting's channel post, where Teams keeps it (verified both ways with Teams on winpc; the test tab was removed again).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Channel meeting pages as Teams desktop.

- PR #95: the organizer page's Optional box, place chips (rooms with their free/busy, removable), meeting tabs with "+N", Teams' Tracking; the team-calendar page without an attendee field; an answered invitation's single "Accepted ▾" menu in Outlook's form.
- TASK-0392's PR: the organizer page's "+" (Add a tab) opens Teams' picker for the meeting and adds the tab on the meeting's channel post, where Teams keeps it; added tabs show after the meeting tabs with Rename, About this tab and Remove.
<!-- SECTION:FINAL_SUMMARY:END -->
