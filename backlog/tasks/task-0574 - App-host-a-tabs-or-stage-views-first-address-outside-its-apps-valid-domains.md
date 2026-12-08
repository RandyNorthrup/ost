---
id: TASK-0574
title: >-
  App host: a tab's or stage view's first address outside its app's valid
  domains
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T04:13:00Z'
updated_date: '2026-12-08T01:11:00Z'
labels:
  - security
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 re-audit (preview #1; TASK-0572 did the task-module part). OST frames a tab's contentUrl or a stage view's address and treats its origin (app_host.js firstOrigin) as the app's, even when it isn't on the app's validDomains, so that page gets getContext, authentication.getUser and the app frame's own NAA answers (SSO tokens, joined teams and chat members are already checked against valid domains in the backend). Teams documents the validDomains rule for dialogs; for tabs it checks contentUrl at setSettings (OST does too, M-02.2c), but a tab made another way (Graph) or a stage view may carry another address. Microsoft's own file-viewer tabs (Excel, Word, PowerPoint), Calendar stage views, Copilot SSR, OneNote and Whiteboard may rely on today's behaviour.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams desktop measured (testpc1/testpc2, test accounts) with a tab whose contentUrl is off its app's validDomains: whether it frames it and which TeamsJS calls it answers
- [x] #2 OST matches it: a first address outside the app's valid domains gets no account answers or NAA tokens beyond what Teams gives, and Microsoft's first-party tabs and stage views still work (checked live)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams client code for how it frames an app address (tryFormatAndGetValidUrl) and measure live with a Graph-made tab whose contentUrl is off the app's valid domains.
2. app_host.js validFirst: tabs and stage views frame only an address on the app's valid domains (domains include tab and connector hosts).
3. Tests + live check of first-party tabs and stage views.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams client code: performFrameLoad -> getFormattedUrl -> tryFormatAndGetValidUrl (module 775554 `_`): the formatted address must match the app's valid domains (validDomains + configurable configurationUrl hosts + static contentUrl hosts + connector configurationUrl host), else "Url is invalid" and no frame.
- Live, Teams desktop 26334 on testpc1 (ost-test1): a OneNote tab made with Graph in OST Test Team / OST test channel 2 with contentUrl https://example.com/?ost=0574 shows "There was a problem reaching this app" with Retry; no iframe is created and no TeamsJS call is made or answered.

- OST: validFirst on channel/chat tabs, meeting tabs, a tab's window and Calendar's pop-out event form; app_host.js frames those only when the first address is on the app's valid domains (now including a connector's page host, as Teams counts it), else Teams' "There was a problem reaching this app" with Retry and no answers.
- Live on linuxlt (this branch): the Graph-made tab is refused with that page (ost-test1 and OST Test 2); OneNote Notes tabs in OST test channel 2 (www.onenote.com) and General (www.microsoft365.com officeunihost) load and initialize as before (ost-test1; as OST Test 2 the frame loads and is answered, but OneNote's own NAA token fails with PERSISTENT_ERROR for that account); Calendar's New event ▸ Open in new window (stage view) loads.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A tab's or stage view's first address is framed only when it is on the app's valid domains, as Teams desktop does.

- Teams (client code tryFormatAndGetValidUrl; live on testpc1 with a Graph-made OneNote tab pointing at example.com): no frame, no TeamsJS answers, "There was a problem reaching this app" with Retry.
- app_host.js: `validFirst` (channel and chat tabs, meeting tabs, a tab's window, Calendar's pop-out event form) requires the first address on the app's valid domains, as dialogs already did; otherwise nothing is framed or answered.
- The app's valid domains include its connector configuration page host, as Teams counts them.
- WebApp.qml shows Teams' "There was a problem reaching this app" page with Retry.

Tests: node test for the refused and accepted first address; Rust test for the connector host. Live (linuxlt): the off-domain tab refused like Teams; Notes tabs (onenote.com, microsoft365.com) and the Calendar pop-out still load.
<!-- SECTION:FINAL_SUMMARY:END -->
