---
id: TASK-0855
title: >-
  Meeting options: Teams Premium's protection rows (Restrict copying,
  watermarks, end-to-end encryption, Prevent screen capture) and meeting theme,
  as Teams
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-17T02:22:00Z'
updated_date: '2026-12-20T23:59:00Z'
labels:
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's Meeting options dialog (TASK-0107) draws a fixed list of 30 rows. With Teams Premium, Teams' Meeting options form, which the service builds for each meeting, has rows OST doesn't.
- On 2026-12-14, Teams showed "Restrict copying or forwarding of meeting content" (IsCopyRestrictionEnforced) under Advanced protection for test2's Meet now (TASK-0779's notes).
- On 2026-12-17, a meeting test2 scheduled carried these keys in its options: WatermarkVbssEnabled and WatermarkVideoEnabled (with their pattern and opacity), MeetingEndToEndEncryption, PreventScreenCapture, DetectSensitiveContentDuringScreenSharing, EnableMeetingBranding and AppliedMeetingTheme.
- OST's dialog shows none of them, so an organizer can't turn them on from OST.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' Meeting options rows for a Teams Premium scheduled meeting and a Meet now are recorded live: labels, order, descriptions, and the keys and values each sets
- [ ] #2 OST's Meeting options dialog shows the same rows for the same meetings, and reads and saves them through the meeting's options as Teams does
- [x] #3 Rows whose keys a meeting's options don't carry (no Teams Premium, or a Meet now) stay hidden, as in Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26334's options data live through OST (no Teams needed): each option's type, category, values, predicate and labels, for a Premium scheduled meeting and a Meet now (s44).
2. Read Teams' form rules from its own code: section order, rows in the reply's order, per-type renderers, alert messages and the dependency rules (kept local; only derived values committed, with their source named).
3. Build the rows in OST's Meeting options dialog (Advanced protection, the theme rows), the Range control, the alerts and the E2EE locks, with QML and Rust tests.
4. Read Teams' dialog live side by side with OST's (AC #1 and #2) and correct what differs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- s44, 2026-12-20 18:32-18:36 UTC, live, OST only:
  - Setup: ost-test2 (Teams Premium; meetx2 on testpc2's WSL) scheduled a test-only meeting and made a Meet now link (start false, never joined). Both were read through the calendar's eventOptions, the reply the Meeting options dialog loads. The meeting was cancelled after (calendar-id fallback).
  - Cleanup, in test2's chat list: the scheduled meeting's chat wasn't listed; the Meet now chat was listed and was hidden with OST's Hide (Teams' Hide) before the slot ended. The coverage agent counts that list.
  - The saved readout is scrubbed of anything token-like and kept off the repository.
  - Scheduled meeting: 41 options, 470 strings. Its ADVANCED_PROTECTION options, in reply order: IsCopyRestrictionEnforced (Boolean), MeetingEndToEndEncryption (Boolean), WatermarkVbssEnabled (Boolean), WatermarkForScreenSharingPattern (RadioGroup tiled/single), WatermarkForScreenSharingOpacity (Range 1-100, 30), WatermarkVideoEnabled, WatermarkForCameraVideoPattern, WatermarkForCameraVideoOpacity, PreventScreenCapture, DetectSensitiveContentDuringScreenSharing.
  - EnableMeetingBranding (Boolean) and AppliedMeetingTheme (List with a valuesMap; predicate EnableMeetingBranding eq "true") are under PRODUCTION_TOOLS.
  - Meet now: 20 options. ADVANCED_PROTECTION holds only IsCopyRestrictionEnforced; the theme rows are still under PRODUCTION_TOOLS.
  - Strings: section titles are meetingsOptions_Categories_<SECTION> (OST looked up meetingsOptions_<SECTION> and so used its own titles); each option has its label, _Info, _True/_False, _AlertMessage, _LearnMore and _LockedBy_<option>.
- From Teams 26334.1703.5459.7547's own code (its hashed-assets, copied read-only from testpc1 2026-12-20, kept local):
  - The form builds its sections from the reply's categories, in the order FEATURED_IN_THIS_EVENT, MEETING_ACCESS, ADVANCED_PROTECTION, ROLES, PRODUCTION_TOOLS, PARTICIPATION, RECORDING_AND_TRANSCRIPTION, COPILOT, ACCESSIBILITY, showing only those the reply has. Rows keep the reply's order.
  - Advanced protection's icon is LockClosed 20.
  - A Range is a Fluent Slider with "<value>%", 10 px apart in a row.
  - An option that's on shows its AlertMessage in a NeutralBackground3 alert (radius 5, padding 5, info glyph, 12/16, Learn more).
  - Dependencies: the watermark pattern and level hide while their watermark is off. End-to-end encryption turns off and locks Detect sensitive content, Interpretation, CART, automatic recording and transcription ("Off"), and locks RecorderOption.
- Built: the Advanced protection section and the theme rows, the reply's predicate, the Range slider, the alerts, the E2EE locks with their LockedBy tooltips, and the section titles from Categories_. The tests are tst_meeting_options_premium.qml (6 cases) and a Rust post_body test for the RadioGroup and Range shapes.

- s45, 2026-12-20 21:25-21:37 UTC, live:
  - Setup: Teams 26334.1703.5459.7547 on testpc2 as ost-test2 (Calendar, the meeting's Edit, then Options) and OST (#808's head 6d168e6ff) as ost-test2 on testpc2's WSL (the calendar's Meeting options for the same meeting) were read side by side, for a test-only meeting OST scheduled.
  - Both dialogs were closed without Apply (Teams: Discard). The options read again after were unchanged ("none" changed, 0 set-options calls). The meeting was cancelled; its chat wasn't listed. Teams was left on Light and signed in.
  - Teams' tabs: Meeting access, Advanced protection (lock icon), Roles, Production tools, Participation, Recording and transcription, Copilot and other AI, Accessibility. OST's dialog listed the same, from the reply's Categories_ strings.
  - Advanced protection, all off: Restrict copying (with its description), End-to-end encryption, Apply a watermark to shared content, Apply a watermark to everyone's video feed, Prevent screen captures, Detect sensitive content (with its description). Rows 44 apart without a description, labels 14/20 700 #616161, switches on the label's row.
  - The shared-content watermark turned on shows its alert 3.2 under the label: 450 wide, #F5F5F5, radius 8, padding 8, info glyph, 12/16 text, Learn more #4F52B2.
  - Then Pattern: two picture cards 217 x 158, 17 apart, 8 under the label; the chosen card edged #5B5FC7, the other #D1D1D1; the radio and name on a 38.4 white strip.
  - Then Transparency level: a Fluent slider 129 wide (rail #616161 4 px, progress #5B5FC7) and "30%" in a 47 x 31 #F5F5F5 box 10 after it, right under the label.
  - E2EE turned on shows its alert and disables Detect sensitive content, interpretation and CART captions, plus Record and transcribe automatically and Who can record and transcribe (these two with the lock and "This option isn't available because End-to-end encryption is on.").
  - Production tools: Who has control of production tools, Enable Green room, Meeting Theme (with its description), Applied meeting theme (dropdown).
  - Meeting access also has "Reject anyone who can't bypass the lobby" (DisableLobby) after Show meeting info on join screen.
  - OST's same steps showed the same rows, alerts and locks. It differed in the Pattern (radios), the slider (full width, no box), the alert's size, and the labels' weight (600). All are fixed after s45, and DisableLobby is added.

- s47, 2026-12-20 23:40-23:46 UTC, live, OST only (#808's head 11853e1f7 harness, testpc1's WSL):
  - Setup: ost-test2 (meetx2, signed in by the run and signed out after) scheduled a test-only meeting and opened its calendar Meeting options.
  - Grabs: Meeting access (DisableLobby), Advanced protection, the shared-content watermark turned on (alert, the two pattern cards, the 129 px slider with "30%" in its box), E2EE turned on (its alert; lockedBy MeetingEndToEndEncryption on Detect sensitive content, Interpretation, CART, AutoRecordAndTranscribeMode and RecorderOption), and Production tools. Side by side with s45's Teams shots, the rows, labels (bold), alerts (450 x 64, radius 8) and controls match.
  - The dialog was closed with its changes dropped and no Apply. The options read again matched the baseline ("none" changed, 0 set-options calls). The meeting was cancelled on the first try; its chat wasn't listed. Log: 0 binding loops.
  - Not done live by design: an Apply. Saving goes through the existing setEventOptions path, and the new types' POST shapes (RadioGroup, Range) are covered by the post_body test.
<!-- SECTION:NOTES:END -->
