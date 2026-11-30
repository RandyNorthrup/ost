---
id: TASK-0394
title: >-
  Personal accounts: invitee's event page and the Reshare older file banner, as
  Teams
status: Done
assignee:
  - '@tperT'
created_date: '2026-11-29T23:16:00Z'
updated_date: '2026-11-30T01:16:00Z'
labels:
  - personal-accounts
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from TASK-0387 (PR #97): only the organizer's personal event page was captured and built (neither test invite reached Personal 2's calendar); the compose box's 'Reshare older file instead' banner for a duplicate file name isn't built, because OST uploads at Send.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An invitee's view of a personal meeting's event page matches Teams for personal use (captured with an invite that reaches the other test account)
- [x] #2 Attaching a file whose name already exists in the chat offers Teams' 'Reshare older file instead' banner
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find why PR #97's invites never showed in Personal 2's Teams calendar (email vs MRI invite; Teams free calendar = Outlook.com calendar via the middle tier calendarView).
2. Get an invite to land on a weekday (P1 organizer, P2 invitee by email and by MRI), capture Teams for personal use's invitee card and page on teams.live.com (P2 headless Chrome on linuxlt), and build it in PersonalEventPage/CalendarView.
3. Capture the compose box's Reshare older file instead banner on teams.live.com (P2), build it: name check at pick (Graph), banner + hover card, Reshare sends the older file (createLink on its SharePoint id, Teams' reference record).
4. Unit tests, harness (--personal-reshare-test, invitee page via --personal-event-test), live checks on linuxlt, cleanup, PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Why PR #97's invites "never reached" Personal 2 (research §17.1): Teams free's calendar is the Outlook.com calendar (MT calendarView). E-mail invites are mailed by Outlook.com and between P1 and P2 they went to Junk Email ("OST TEST 387 attendee view", "OST TEST 394 invitee email"): a junked meeting request is never added to the calendar. "OST TEST 387 attendee view 2" did land, but on Sunday 11/29, and Teams free's calendar opens in Work week (Mon-Fri), so it only showed in Week view. MRI (Teams contact) invites reach no one (no mail, no event). P1 is now a safe sender in P2's Outlook.com (Not junk ▸ never junk).
- OST Personal 1 got suspended mid-task: its third invitation answered 403 ErrorAccountSuspend ("Account suspended. Follow the instructions in your Inbox to verify"), then every P1 call (middle tier, chat service, Graph) answered 401/403; its web sign-in stops at "Verify your email" / "We couldn't send the code" (already failing at 15:18 PST, before this task sent anything). Needs Randy (Outlook.com verification).
- Invitee view captured on teams.live.com as P2 on the invite that landed (cancelled by its organizer): card (struck-through title, Remove from calendar, Open meeting chat, organizer row) and page (Join, Remove from calendar, Open meeting chat circle, Share; read-only card; attendees by address; Meeting options kept). Remove from calendar = DELETE {mt}/v2.0/me/calendars/events/{iCalUID}, 204, toast "Event was successfully removed" (done on that event: it was the PR #97 leftover). RSVP (not cancelled) from Teams free's peek/page code: RSVP ▾ with Accept/Tentative/Decline.
- Reshare older file instead captured on teams.live.com as P2 (banner styles, hover card, Reshare: DELETE copy, createLink on the older file's SharePoint id, reference record with sharepointIds null) — research §17.3.
- Built: ComposeBox banner + hover card + chip names; Conversation checks the name at pick (Graph), "reshare:" send lines; personal_files::{older_chat_file, upload_copy_name, renamed_name, reshare_record, reshared_record}; PersonalEventPage invitee header (RSVP / Remove from calendar / Open meeting chat), CalendarView invitee card; calendar::personal_remove_from_calendar; personal RSVP goes through the middle tier respond (not OWA). Harness: --personal-reshare-test, --personal-invitee-test, --personal-event-view; examples/personal_schedule.
- Live (linuxlt, OST with its own XDG folders, OST_MIC_DEVICE=ost_tperT_mic, no calls): as P1 (tpercp1 copy) and as P2 (own profile tperT2, OST_NO_KEYRING): attach a taken name → banner, chip "OST TEST 394 reshare 1.txt", hover card, Reshare → chip shows the older name, Send posts the older file (encoded objectUrl, its existing link); Teams web shows OST's reshared message as its own chip. Invitee card/page rendered from the captured invitation (cancelled and not) and compared with Teams' captures.
- Not verified live: RSVP on a live invitation (needs a new invitation from P1, suspended); Remove from calendar from OST (the only invitee event was removed in the Teams capture).
- Cleanup: P2 self-chat test messages deleted (4), P2's "OST TEST 394 reshare.txt" deleted (twice), the invite mail deleted, the cancelled PR #97 event removed from P2's calendar. Left on P1 (locked, every call 401/403): meetings "OST TEST 394 invitee email" (objectId …AAvwAAAE=) and "OST TEST 394 invitee mri" (…AAvwBAAAA) on Tue 12/1, two file messages 1795996095237 / 1795996153017 in chat 19:uni01_ru62pr7flyfldfokj4wjvg67uunk34y2tfz54g22b5253v2a5sfa@thread.v2, and Microsoft Teams Chat Files/OST TEST 394 reshare.txt (77AC230600C33285!s2295996dfc004da59fdc408390c0931b).

- Codex review (PR #106): the page now names the RSVP answer only once it is saved (refreshed from the calendar too); the reshare banner moves on to the next taken name after Reshare or Close. Rechecked live after the fixes (P2, a taken name, banner → Reshare → chip shows the older name; nothing sent).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Personal accounts (Teams free): an invitee's event card and page, and the compose box's "Reshare older file instead", captured on teams.live.com first (research §17).

Why PR #97's invites never showed: Teams free's calendar is the Outlook.com calendar; e-mail invitations between the test accounts went to Junk Email (never added to the calendar), the one that landed was on a Sunday (hidden by the default Work week), and invitations by Teams contact (MRI) reach no one.

Changes:
- Invitee view: CalendarView card (RSVP ▾ Accept/Tentative/Decline, or for a cancelled meeting a struck-through title and Remove from calendar; Open meeting chat; the organizer) and PersonalEventPage header (Join, RSVP or Remove from calendar, Open meeting chat, Share), read-only card with the event's own location and Meeting options.
- Remove from calendar: DELETE {mt}/v2.0/me/calendars/events/{iCalUID} + Teams' toast; a personal account's RSVP goes through the middle tier's respond instead of Outlook on the web.
- Reshare older file instead: OST checks a picked file's name in Microsoft Teams Chat Files; a taken name shows Teams free's yellow banner (copy name on the chip, "in a Teams chat." hover card with the older file's last change) and Reshare sends the older file with Teams' reference record (createLink on its SharePoint id).
- Harness: --personal-reshare-test, --personal-invitee-test, --personal-event-view; examples/personal_schedule (test meetings as a personal account).

Tests: cargo test --lib -- personal (55 passed, GitHub agent build); clippy via ghbuild.
Live (linuxlt): reshare banner/hover card/reshare+send as OST Personal 1 and 2, seen on Teams web; invitee card/page rendered from the captured invitation and compared with Teams.

Not verified live: RSVP on a live invitation and OST's Remove from calendar request — OST Personal 1 was suspended by Outlook.com mid-task (ErrorAccountSuspend, then 401/403 everywhere), so no new invitation could be sent; its test meetings, two file messages and one file are left until it is restored (ids in the notes).
<!-- SECTION:FINAL_SUMMARY:END -->
