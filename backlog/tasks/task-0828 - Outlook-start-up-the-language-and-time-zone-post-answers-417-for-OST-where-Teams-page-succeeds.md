---
id: TASK-0828
title: >-
  Outlook start-up: the language and time zone post answers 417 for OST, where
  Teams' page succeeds
status: To Do
assignee: []
created_date: '2026-12-15T12:21:00Z'
updated_date: '2026-12-23T05:59:00Z'
labels:
  - calendar
  - outlook
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
#597 (TASK-0809) makes Outlook's start-up before OST's first Outlook request, as Teams' hosted calendar boots: StartupData, and when it names a language/time-zone error, the language and time zone post (owa/lang.owa?app=Calendar, saveLanguageAndTimezone=1), then StartupData again. On OST Test 5's first run (2026-12-14 08:13 UTC) StartupData answered 204 with OwaInvalidUserLanguageException and OST's post answered 417 Expectation Failed (no X-OWA-Error); the mailbox worked all the same (every action 200 after it). The post on its own (the harness's --cal-outlook-language=1, 2026-12-15 12:04 UTC, test5, cal33 = #597 at e3e54eeb7) answered 417 again, with the start-up's cookies (ClientId, OIDC, SuiteServiceProxyKey, UC), the body as the page writes it (localeName=en-US&tzid=America/Los_Angeles&saveLanguageAndTimezone=1), Accept, Accept-Language and the page's canary placeholder (no X-OWA-CANARY cookie was set). Graph's mailboxSettings now read the same for test5 and for OST Test 6 (set up by Teams on the web): timeZone Pacific Standard Time, language en-US (English (United States)), so the 417 left nothing visibly unset. Teams' own post was never captured (the hosted calendar's first boot happens as Teams on the web loads, before a capture attached); OST Test PK (never opened in Outlook) couldn't be used: OST's sign-in for it needs its MFA, and ost-signin's run didn't complete (2026-12-14 and 2026-12-15).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' own lang.owa request (headers, cookies, body) captured on a mailbox never opened in Outlook, from before Teams on the web loads
- [ ] #2 OST's post matches it and answers 2xx on a fresh mailbox
- [ ] #3 Graph's mailboxSettings show the time zone and language saved after OST's first run
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What the 417 costs (calendar agent, 2026-12-23, from main's outlook_boot and the runs above):
- Seen so far: nothing. On OST Test 5 the post answered 417 twice, yet every Outlook action after it answered 200, and Graph's mailboxSettings read the same time zone and language as OST Test 6's (set up by Teams on the web). OST logs a warning ("Outlook refused the language and time zone post"), asks StartupData again and carries on.
- The cost if a mailbox really stays without them (not seen yet): StartupData keeps naming the language error, the start-up gives up after its four tries (about 6 s), and the first Outlook request waits for it (never more than 15 s), again every 5 minutes. Every Outlook action then answers an empty 204, which OST shows as "Outlook gave no answer (204)": an event's Outlook details (GetCalendarEvent), the week from Outlook (GetCalendarView), Accept/Tentative/Decline (RespondToCalendarEvent), saving an event (UpdateCalendarEvent), Cancel meeting (CancelCalendarEvent), the charm and categories (UpdateItem, UpdateMasterCategoryList), removing an attachment (DeleteAttachment), the groups list (GetUserUnifiedGroups) and Outlook's settings (GetOwaUserConfiguration). That lasts until the mailbox is opened once in Outlook on the web or in Teams' own calendar. This is TASK-0809's symptom on OST Test 3, 4 and 6 before their start-up was made.
- So the open question is the live one (AC #1): Teams' own post on a mailbox never opened in Outlook, to see what OST's lacks (417 is "Expectation Failed"; no X-OWA-Error said why). It needs a fresh test mailbox whose sign-in OST can complete (OST Test PK's needs its MFA). No code changes until that capture exists.

Left as it is: no code until Teams' own post is captured (coordinator, 2026-12-23).
What that capture needs is a fresh mailbox: a test account whose mailbox has never been opened in Outlook on the web, in Teams' calendar or in OST (so its StartupData still names the language error). OST must also be able to sign in to it without anyone's help: no MFA prompt, its password in creds.md for ost-signin. Teams' first boot of the hosted calendar for it must be captured from the very start, with the capture attached before Teams opens the Calendar app for the first time, so that lang.owa's request (headers, cookies, body) and answer are seen. OST Test 5 and 6 are spent (their settings are saved), and OST Test PK needs its MFA. So a new mailbox, or PK without MFA, is the prerequisite.
<!-- SECTION:NOTES:END -->
