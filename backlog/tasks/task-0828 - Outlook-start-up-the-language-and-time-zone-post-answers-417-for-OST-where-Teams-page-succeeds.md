---
id: TASK-0828
title: >-
  Outlook start-up: the language and time zone post answers 417 for OST, where
  Teams' page succeeds
status: To Do
assignee: []
created_date: '2026-12-15T12:21:00Z'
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
