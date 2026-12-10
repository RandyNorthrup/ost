---
id: TASK-0625
title: >-
  Pre-join extras as Teams: participant summary and series icon, narrow layout,
  alert banners, anonymous/consent/OTP flows
status: In Progress
assignee:
  - '@claude-people-pane'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-10T00:29:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §2, L348-L363, L407-L410, L421, L440): the header shows the H1 title ("Microsoft Teams meeting" without one), and for Scheduled/Recurring meetings after 5000 ms the date, "start – end TZ", a participant summary ("Organizer joined" / "n others joined" with an "In this meeting" popover) and the recurring-series icon. Below 720 px the pre-join shows only the selected audio option plus a "More audio options" chevron and popover. Alert banners: watermark, audio-only, screen-capture protection; overflow / view-only notices. Rare flows: anonymous name box and validation, consent / CAPTCHA, email OTP verification, early-leave drop survey.
Gap items: docs/parity/gaps-calls-meetings.md §14 (4 items: narrow layout, header, account/anonymous/consent flows, alert banners).
Built so far: desktop/qml/PreJoin.qml header with title and times (L600-L604), account card with Change (L380), town hall Join as split button (L137, L1172); minimumWidth is still 1000 (L221).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The pre-join header shows the participant summary with its popover and the recurring-series icon for scheduled meetings, after Teams' delay, checked side by side with Teams desktop
- [x] #2 Below 720 px the pre-join switches to Teams' narrow layout with "More audio options"
- [x] #3 Watermark, audio-only and screen-capture-protection banners and the view-only notice show when the meeting has them
- [ ] #4 Each rare flow (consent/CAPTCHA, email OTP, drop survey) is either built as Teams or recorded as not reachable for signed-in desktop users with evidence
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Header: date line, then after prejoinMeetingContextDetailsDelayInMs (5000) the participant summary (calling-app hW: the organizer counted apart) with its "In this meeting" popover, and the recurring-series icon; measured on testpc2 (no summary with nobody in).
- Narrow (< 720): logo and title on one row, a single audio card with "More audio options" (popover options 48 tall with Teams' subtitles), Cancel and Join now sharing the width, the page scrolling; measured on Teams desktop 26304 at 700 wide (its minimum 374). OST captured at 700.
- Alerts (calling-app fO, tenant ECS enableAlertForPreJoin on): prevent screen capture first ("This Teams platform doesn't have protection against screenshots, so video will be turned off." + Learn more), then a watermark ("You won't see meeting video. ..."), as on a platform that can neither (meeting_options::prejoin_alert, unit-tested). The View-only notice and WatermarkStreamingJoinAudioOnly need ECS enablePreJoinUxForStreamingAttendees off; it's on in prod, so they don't show for anyone. Not seen live (no Premium meetings in the test tenant).
- AC4 (rare flows): open. Teams' pre-join dialog manager stops Join now while preMeetingConsent.isRequired (enforceConsentToJoinResult) or isCaptchaRequired; the drop survey is Microsoft's SSFC feedback. Evidence for reachability by signed-in desktop users still to be gathered.

- AC4 code reading (2026-12-09): CAPTCHA and pre-meeting consent are decided by the service per participant, not by the client for anonymous users only: Teams reads them from our own roster entry (calling-pluginless: self participant enableCaptcha, enforceConsentToJoin, preMeetingConsentInfo, otpIdentity, set from the roster and by setEnableCaptcha / setEnforceConsentToJoin), and calling-app's pre-join stops Join now while preMeetingConsent.isRequired or isCaptchaRequired (useGetEnableCaptchaFromObservable: observableCall.enableCaptcha; useGetEnableCaptchaFromRetry: joinOptions.isCaptchaEnabledOnRetry after a CAPTCHA-verification denial). So a signed-in desktop user can be sent them; they are not built yet (the consent and CAPTCHA dialogs and their replies). The drop survey (enablePreJoinDropSurveyTriggers, SSFC) is Microsoft's own feedback form: not applicable to OST.

- Built so far: AC1-3. AC4's CAPTCHA, pre-meeting consent and email code (otpIdentity) flows follow in their own PR.

Email-code (otpIdentity) path: N/A for OST (coordinator agreed 2026-12-09). Evidence, Teams 26304 calling-app: the roster's details.otpIdentity and the 403/5861 refusal (email not in the invite list) drive isEotpUser and _showAuthDialogOnDisconnect("eotp"), which re-opens the email one-time-passcode sign-in that only anonymous guests use when the meeting requires verified email; a signed-in user never gets that dialog. OST always joins signed in, so it shows 5861 as a plain refusal (RetryScreen emailNotInvited, Dismiss only) and never asks for a code.

CAPTCHA, live (2026-12-10): can't be produced any more. Tried: (1) Teams PowerShell (Set-CsTeamsMeetingPolicy -CaptchaVerificationForMeetingJoin): the MicrosoftTeams module isn't installed on testpc1/testpc2 and its device sign-in needs Randy's Authenticator approval, so not used. (2) Teams admin center (scnetsolutions, the organizer ost-test3's tenant), Meetings > Meeting policies > Add, Meeting join & lobby: there is no 'Require a verification check from' setting any more; the section has 'Anonymous users can join a meeting after verifying' (By email code / No) and 'Manage external bots and their access to meetings' in its place. (3) Microsoft Learn's join-verification-check page (the CAPTCHA setting's documentation) now redirects to manage-external-bots (updated 2026-11-24), and a Message Center summary (handsontek, 'Retirement of CAPTCHA for meeting join') gives the setting locked from May 2026 and removed from PowerShell in July 2026. Nothing was changed for this attempt. Teams 26304 still carries the CAPTCHA dialog and its strings, so OST keeps its port for a service that still sends enableCaptcha; the strings stay matched by content with the calling_captcha_* locale keys (not seen live).
<!-- SECTION:NOTES:END -->
