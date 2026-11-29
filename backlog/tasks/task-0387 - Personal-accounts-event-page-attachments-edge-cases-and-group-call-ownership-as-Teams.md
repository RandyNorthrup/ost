---
id: TASK-0387
title: >-
  Personal accounts: event page, attachments edge cases and group-call
  ownership, as Teams
status: Done
assignee:
  - '@tperN'
created_date: '2026-11-29T18:44:00Z'
updated_date: '2026-11-29T20:55:00Z'
labels:
  - personal-accounts
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups left by PR #87 and #93: the personal event page is still the work (Outlook-style) page; videos sent through Attach media go as plain files; the Files tab Upload button and files in a group chat weren't checked live; an outgoing group call from the chat's creator fails with 409/5704 (Teams web fails too, so check whether it's the test chat).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A personal account's meeting event page matches Teams for personal use's
- [x] #2 Attach media sends a video the way Teams free does (captured first)
- [x] #3 The Files tab's Upload and files in a personal group chat work as in Teams (checked live)
- [x] #4 Group calls from a personal group chat work for every member as in Teams, or the 409 is shown to be a property of the test chat and documented
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture on teams.live.com (P1/P2 headless Chrome on linuxlt): video via Attach media, the Files tab Upload, group chat files, the event page, the group call 409.
2. Files first (PR #93 does not touch them): video card + player, Files tab Upload menu + conflict dialog + cloud attach, video chips.
3. After PR #93 merges: rebase, then the personal event page (read view, edit, Share, Cancel) and its card in the calendar; MRI attendees.
4. Group call 409: compare a freshly made group chat (P1 creator) with the test chat; fix or document.
5. Live-check in OST on linuxlt as Personal 1 (own XDG folders, virtual mic), clean up test files/messages/events.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Captured on teams.live.com (P1/P2 headless Chrome on linuxlt): research §15 (videos, Files tab Upload, group chat files, event page, the 409).
- Videos: Teams free sends a video as a plain file record (OST already did); a lone video shows OneDrive's player over a 56 px chip. OST: poster from Graph thumbnails via the link, play downloads via the link into OST's player (+ Open in browser); 240 px video chip in compose.
- Files tab: Upload menu (Attach cloud files / Upload from this device), conflictBehavior=fail + "This file already exists" (Upload a copy → name (1), Replace), each file its own message; tab records as Teams'.
- Group calls: on a fresh API-made 2-person group chat P1's first web Audio call connected; every later Audio call (P1 OST, P1 web, P2 web) failed 409/5704 pointing at that first conversation; the old test chat now fails for P2 too. Service behaviour → documented (§15.4); OST shows Teams' "Sorry, we couldn't connect you." screen.
- Event page: PersonalEventPage (read view, edit, Share meeting invite, Cancel), Teams free's card in the calendar; MRI attendees sent unpadded (Teams web itself gets 400 FailedToInviteFewAttendees).
- Not done: the compose box's "Reshare older file instead" banner (OST uploads at Send).

- Live (linuxlt, OST as Personal 1, own XDG folders, OST_MIC_DEVICE=ost_tperN_mic, mic watcher: no stream on a real mic): Files tab upload / conflict copy / replace; a video sent from compose shown as a player and played; Teams web (Personal 2) sees OST's video as a player; event page read/share/edit+save/cancel on two events (an MRI attendee and an email attendee), saves 200; group chat Audio call 409 → Teams' failed screen.
- Cleanup: test messages deleted from "OST TEST 299 personal group", the 8 test files deleted from Personal 1's Microsoft Teams Chat Files, "OST TEST 387 group call A" deleted for both, both test events cancelled and their meeting chats hidden.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Personal accounts (Teams free) edge cases, captured on teams.live.com first (research §15).

- Videos: Teams free sends a video as a plain file record (OST already did). A message whose only file is a video now shows OneDrive's player as Teams does: 364 x 205 poster (Graph thumbnail through the link), play in the middle, Open in browser; Play downloads the file through the link into OST's media player (Teams' controls plus Open in browser); the 56 px chip under it. Video chips use the purple video icon; compose's video chip is 240 wide without the link line.
- Files tab: Upload opens Attach cloud files / Upload from this device; each file goes as its own message with Graph's conflictBehavior=fail; a taken name shows "This file already exists" with Upload a copy (name (1).ext) and Replace; Attach cloud files sends at once; records match the tab's own.
- Group chat calls: after a two-person group chat's first Audio call, every later one fails 409/5704 for every member, in OST and on Teams web alike (service behaviour, §15.4); OST shows Teams' "Sorry, we couldn't connect you." with Try again / Dismiss.
- Event page: PersonalEventPage (read view, Edit with Save, Share meeting invite, Cancel meeting, Participants) and Teams free's event card (My calendar, Join, Edit); Meeting options in edit; Teams contacts invited by MRI are saved unpadded (Teams web gets 400 FailedToInviteFewAttendees).

Tests: cargo test --lib -- personal (50 passed). Live: OST as Personal 1 on linuxlt with Teams web as Personal 2.
<!-- SECTION:FINAL_SUMMARY:END -->
