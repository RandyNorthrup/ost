---
id: TASK-0392
title: >-
  Channel meetings: room free/busy and the Meetings pane opening the
  team-calendar page, as Teams
status: Done
assignee:
  - '@tcmS'
created_date: '2026-11-29T22:22:00Z'
updated_date: '2026-11-29T23:55:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from TASK-0384 (PR #95): for a booked room Teams shows Free (it checks a shifted time window) while OST shows Busy; and the Meetings pane opens your own copy of a channel meeting when you have one, while Teams opens the team-calendar page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A booked room's free/busy on the meeting page reads as Teams shows it, with Teams' time window
- [x] #2 Opening a channel meeting from the Meetings pane opens the page Teams opens
- [x] #3 TASK-0384 AC #5: '+' Add a tab on a channel meeting opens Teams' app picker and adds the tab where Teams stores it (removed again after the live check)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research in Teams desktop (winpc, ost-test1, CDP): the chip free/busy rule in Teams' calendar bundle, the Meetings pane's page, and where "+" stores a channel meeting's tab (add one Website tab to Design review, then remove it).
2. AC1: MeetingForm chips use Teams' getStatus rule (organizer page, times unchanged: Accepted -> Free; Tentative+Tentative -> Free); rooms carry their answer; availability asks five days as Teams.
3. AC2: showChannelMeeting always opens the team-calendar page (haveIcal lookup removed).
4. AC3: tab home "<channel>;messageid=<post>" in api::tab_add (message properties); IcKind::TabChannelMeeting (team scope, meeting contexts, meeting apps hoisted); "+" on the organizer page, added tabs listed with Rename/About/Remove; TabConfigDialog without "Post to" for a meeting.
5. Harness --add-meeting-tab/--remove-meeting-tab; unit tests.
6. Live: baseline the meeting; book OST Test Room from Teams, compare chips (Teams vs OST), take it off, restore exactly, delete OST Test 2 re-sent copies; add/remove a tab from OST and check Teams shows it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams reference (winpc, ost-test1, CDP, 2026-11-29). Free/busy: the "shifted window" was a misreading. Teams' scheduling form (calendar bundle 374080, class Ti.getStatus) shows an invitee's chip (a room too) as Free on the organizer's page (displayMode Edit) while the times are unchanged when they accepted, or answered Tentative and are Tentative; otherwise their free/busy for the meeting time. Its provider's window shift (zT: the event zone's offset minus the machine's) only undoes its wall-clock representation; the request is `PUT {mt}/v2.0/me/calendars/schedules` from the local midnight for 5 days (numberOfDays 5). Status ranking Free < Unknown < WorkingElsewhere < Tentative < Busy < OOF (as OST's).
- Meetings pane: clicking Design review (ost-test1, organizer, has a copy) reads `GET {mt}/v2.0/groups/smtp:OSTTestTeam@…/calendars/events/<team event id>` and opens the team-calendar event's organizer page; OST opened your copy.
- "+" on the organizer page opens Teams' Add an app picker (Word, Whiteboard, Polly, Polls, See all; See all adds OneNote, PowerPoint, Excel, Visio, Forms, SharePoint, Workflows, Planner, Power BI, PDF, Website (Link), SharePoint Pages, Power Apps). Its launch options (bundle 539083, ChannelMeetingSchedulingForm): installationScope Team, the team-scope tabs with no context or a meeting context, tabConfigurationData {messageId}, hoistMeetingOptimizedApps (module 266405/828658: MRU order, then meeting apps first). Website's dialog has no "Post to …" checkbox.
- Where the tab lives: Save sent `PUT {chatsvc}/v1/users/ME/conversations/<General>/messages/1795643454739/properties?name=tab::dc003afb-…` with `{"tab::…":"{\"id\":…,\"order\":110000,\"definitionId\":\"com.microsoft.teamspace.tab.web\",\"directive\":\"webpage-tab\",\"type\":\"tab:\",\"settings\":{url, websiteUrl, dateAdded},\"name\":\"Website%20(Link)\"}"}`: the meeting's channel post's message property. The tab showed after Q&A (+2: Q&A, Website (Link)); its chevron menu: Rename, About this tab, Remove; Remove asks "Want to remove this tab?" / "The Website (Link) tab will be permanently removed." and sends the same PUT with `""`. Added and removed again in Teams (22:30-22:32 UTC); no post, no calendar change.

- Live (linuxlt, harness, ost-test1; Teams desktop on winpc as ost-test1 side by side):
  - AC2: the Meetings pane's Design review opened the team calendar's page (calendar group:1fac3ae3…, organizer's editable page, Join; Tracking OST Test 1 Organizer / Optional OST Test 2), as Teams.
  - AC3: "+" opened the picker for the meeting (kind channelMeeting on the post, the team's apps, meeting apps first); Website (Link) saved https://example.com as tab::839498d2… on the post; OST listed it after Q&A under "+1" with Rename / About this tab / Remove; Teams on winpc then listed the same tab id under "+2" (Q&A, Website (Link)). OST's Remove sent the post's property "" and the post has no tab property left (GET of the message). Teams desktop kept showing the tab from its cache after OST removed it (it updates its own Remove locally).
  - AC1: OST Test Room booked by hand (middle tier PUT, wall-clock 14:00-14:30 PacificSt), the room accepted and its free/busy then had Busy 22:00-22:30Z. Teams' room chip: "Free" (its schedules answer carried that Busy block); OST's room chip: "Free"; both Tracking Rooms: OST Test Room Accepted.
- Calendar safety: baseline recorded before (team event subject, times, location, 3 meetingLocations, body, attendees/answers; ost-test1's copy …eQ2inAAA= accepted; OST Test 2 only the 11 AM meeting; room free). Booking sent meetingLocations [] with the place unchanged: the service made one place of the location. Restored with two updates (place "Microsoft Teams Meeting; OST Test Room" and the room dropped, then the first two original entries sent with that place unchanged, which the service put before it): the team event is the baseline again except appointmentSequenceNumber/lastModifiedTime and OST Test 1's answer time (still Accepted); ost-test1's copy same id, accepted, not cancelled; OST Test 2's re-sent 2 PM copy deleted; the room is free again.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Channel meeting follow-ups, measured in Teams desktop (winpc, ost-test1, through its debugger) and checked side by side.

- Room free/busy (AC1): Teams has no shifted window: its scheduling form shows an invitee or room that accepted as Free on the organizer's page while the times are unchanged (and Tentative/Tentative as Free), since the meeting itself makes them busy. MeetingForm's chips follow that rule; rooms carry their answer; free/busy is asked for five days from the meeting's day, as Teams asks.
- Meetings pane (AC2): a channel meeting opens the team calendar's page, as Teams does even when the meeting is in your calendar (the haveIcal lookup is gone). That page now takes the event's Show as from its detail (Teams: "Show as: Free").
- Add a tab (AC3, TASK-0384 AC #5): Teams keeps a channel meeting's tabs on its channel post (`PUT {chatsvc}/v1/users/ME/conversations/{channel}/messages/{post}/properties?name=tab::{id}`, Remove sends ""). api::tab_add takes a `<channel>;messageid=<post>` home for reading, adding, renaming and removing; `IcKind::TabChannelMeeting` (team scope, meeting contexts, meeting apps first); the organizer's page has "+", lists added tabs after Q&A with Rename / About this tab / Remove (MeetingTabDialog), opens a website tab in the browser and hosts an app tab; the Website dialog has no "Post to …" for a meeting.

Live: AC1-3 checked on linuxlt against Teams on winpc (see notes); the Design review meeting was restored to its recorded state and OST Test 2's re-sent copy deleted.
Tests: unit tests for the post home and the picker's filter/hoist; cargo test (tab_add, store_content, calendar) green.
<!-- SECTION:FINAL_SUMMARY:END -->
