---
id: TASK-0397
title: >-
  Personal accounts: live RSVP and Remove from calendar, and cleanup of
  TASK-0394's leftovers
status: In Progress
assignee:
  - '@rsvp397'
created_date: '2026-11-30T02:04:00Z'
updated_date: '2026-11-30T03:46:00Z'
labels:
  - personal-accounts
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from TASK-0394 (PR #106): OST Personal 1 was suspended by Outlook.com mid-run (403 ErrorAccountSuspend; web sign-in asks to verify the email). Once Randy restores it: send a real RSVP and a Remove from calendar from OST as an invitee and compare with Teams; then remove the leftovers (two test meetings on Tue 12/1, two file messages in the Personal 1 and Personal 2 chat, 'Microsoft Teams Chat Files/OST TEST 394 reshare.txt'; ids in TASK-0394's notes).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An invitee's RSVP (Accept, Tentative, Decline) and Remove from calendar sent from OST work as in Teams, checked live
- [ ] #2 TASK-0394's leftover test meetings, messages and file on OST Personal 1 are removed
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Restore OST Personal 1 (email code to ost-test1).
2. Capture Teams free's RSVP (card and page) and Remove from calendar (card and page) on teams.live.com as OST Personal 2, with Teams meeting invitations from OST Test 3 (examples/create_event, cancelled with delete_event).
3. Make OST send the same requests and show the same card/page (unit tests, harness --personal-rsvp-test), check live from OST as OST Personal 2 on testpc1 (WSL).
4. Remove TASK-0394's leftovers on OST Personal 1 / 2; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- OST Personal 1 not restored: login.live.com takes the password but "Almost there" can only send a code to ost-test1, and "Send code" answers "We couldn't send the code" (tried twice at 18:15 PST; ost-test1's mailbox shows 7 Personal 1 codes already sent that day, 10:46-12:23). The coordinator said to ask for at most one code a day; not retried. "Don't recognize these?" leads only to changing security info (30-day wait), not used.
- Teams free captured live (teams.live.com as OST Personal 2, headless Chrome on linuxlt; invitations from OST Test 3): research §17.4. RSVP = PUT {mt}/v2.0/me/calendars/events/{objectId}/respond {responseType, sendResponse, comment}, same from card and page (OST sent the calv2 form: by iCalUID with eventType/eventStartDateTime and attendance). Card keeps open on Accept/Tentative with plain icons; page RSVP keeps arrow-reply-down; Decline removes the event (page goes back). Remove from calendar: card DELETE by objectId without toast, page DELETE by iCalUID with "Event was successfully removed". Invitee card shows location and the meeting link (Copy link) rows.
- Built: calendar::personal_respond (+ url/body helpers), personal_remove_from_calendar by objectId or iCalUID, backend personalRemove {card}; CalendarView card (stays open, plain icons, location/link rows, Copy link), PersonalEventPage (reply icon, plain menu icons, Decline back); harness --personal-rsvp-test=<subject> --personal-rsvp-steps=card:Tentative,Accept,Decline,remove,card:remove.
- Live OST run (testpc1 WSL, own XDG folders, OST_NO_KEYRING, BROWSER=/bin/true, virtual mic ost_rsvp397_mic; OST Personal 2 signed in with teams-cli login --personal, device code confirmed in the linuxlt Chrome): the card showed RSVP, location, link + Copy link, Open meeting chat, organizer as Teams; card Tentative and page Accept were sent in Teams' form and the calendar then read Tentative, then Accepted, but each answer came back 403 and the page Decline too: OST Personal 2 had just been locked by Outlook.com (login.live.com: "Your account has been locked ... show you're human", a press-and-hold challenge; every middle-tier call 401, Teams web too). Most likely cause: four RSVP mails to an outside address within five minutes from the Teams web capture (18:50-18:55). Not attempted: the press-and-hold challenge (a bot check; needs Randy).
- Not verified live: OST's answer with a 204 (only the state change), Remove from calendar from OST (card or page).
- Test meetings: OST TEST 397 rsvp teams / rsvp ost / decline page cancelled by OST Test 3 (organizer side gone); remove teams and remove page were removed from P2's calendar in Teams; left in OST Personal 2's calendar (locked): cancelled copies of "OST TEST 397 rsvp ost" and "OST TEST 397 remove ost" (and of the two declined ones, if Outlook.com kept them).
- TASK-0394's leftovers on OST Personal 1 not removed (Personal 1 still locked).

- Built so far: OST answers invitations (RSVP) and removes cancelled ones as Teams for personal use does (requests, card, page; PR #108, unit tests); left: a live 204 answer and Remove from calendar from OST, and TASK-0394's leftovers, once Randy unlocks OST Personal 2 (press-and-hold challenge) and OST Personal 1 (its email code).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Personal accounts (Teams free): an invitee's RSVP and Remove from calendar now send what Teams for personal use sends, and its card and page look the same; captured live on teams.live.com (research §17.4).

What Teams free does (OST Personal 2, invitations from OST Test 3):
- RSVP from the card or page: `PUT {mt}/v2.0/me/calendars/events/{objectId}/respond` `{responseType, sendResponse: true, comment}`. OST sent the calv2 calendar's form (by iCalUID with `eventType`/`eventStartDateTime` and `attendance`).
- Remove from calendar: the card by objectId (no toast), the page by iCalUID ("Event was successfully removed"). OST used the iCalUID and the toast for both.
- The card stays open on Accept/Tentative and names the answer with the plain checkmark/question/dismiss icons; the page's RSVP keeps the arrow-reply-down icon; Decline takes the event off the calendar (the page goes back at once). An invitee's card also lists the location and the meeting link with Copy link.

Changes:
- `calendar::personal_respond` (Teams free's request; Follow and proposals refused for personal accounts; the server's reason in the error), `personal_remove_from_calendar` by objectId or iCalUID; backend `personalRemove {card}` (toast only from the page).
- CalendarView invitee card: stays open on Accept/Tentative and updates when saved, plain icons, location and link rows with Copy link (checkmark once copied); PersonalEventPage: reply icon, plain menu icons, Decline goes back. New icon arrow-reply-down-20 (Fluent, MIT).
- Harness `--personal-rsvp-test=<subject> --personal-rsvp-steps=card:Tentative,Accept,Decline,remove,card:remove`.

Tests: `cargo test --lib -- personal` 57 passed (testpc1), new personal_rsvp_is_teams_frees_request and personal_remove_from_calendar_addresses; clippy via ghbuild; cargo fmt --check.

Live (testpc1 WSL as OST Personal 2): the invitee card matched Teams' (RSVP, location, link + Copy link, Open meeting chat, organizer); card Tentative and page Accept went out in Teams' form and the calendar then read Tentative, then Accepted, but answered 403: Outlook.com had just locked OST Personal 2 (four RSVP mails during the Teams capture), and its unlock is a press-and-hold "prove you're human" challenge, left for Randy.

Not done: a 204 answer and Remove from calendar from OST live; TASK-0394's leftovers on OST Personal 1 (it still can't get its unlock code: "We couldn't send the code", seven codes already sent that day). Both accounts need Randy (see notes).
<!-- SECTION:FINAL_SUMMARY:END -->
