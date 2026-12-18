---
id: TASK-0779
title: >-
  Watermarked meeting: OST's audio-only experience and Share disabled reason,
  live with Teams Premium
status: Done
assignee: []
created_date: '2026-12-13T19:05:00Z'
updated_date: '2026-12-17T12:53:00Z'
labels:
  - calls
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0626 built the Share disabled reasons from Teams 26304's ShareButton rules, including the audio-only case for a meeting with a watermark or screen-capture protection that the client can't enforce, but only from Teams' source: no watermarked meeting could be made without Teams Premium. test1/test2/test3 now have Teams Premium (trial until 2027-01-12). Organize a meeting in Teams 26334 with Meeting options > Advanced protection > Apply a watermark (to shared content / to everyone's video), join it in OST and in Teams, and compare what OST shows (pre-join and in-meeting banners, audio-only stage, Share button state and tooltip) with what Teams shows a client that can't enforce the watermark (read Teams' rules for which clients get audio-only). Pre-join banners are TASK-0625's; this task covers the in-meeting side.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams 26334's behaviour for a watermarked meeting is recorded: what an enforcing client (Teams desktop) and a non-enforcing client see, from a live meeting
- [x] #2 OST joins a watermarked meeting as Teams treats a client that can't enforce the watermark: stage, banners and the Share button's disabled tooltip, checked side by side
- [x] #3 The test meeting is cancelled afterwards
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-14 01:12 UTC, Teams 26334 on testpc2 as ost-test2 (Teams Premium active), in its own Meet now: Controls > "View more options" (Meeting options).
  - Advanced protection: "Require unverified participants to verify their info before joining" (off) and "Restrict copying or forwarding of meeting content" (off).
  - Also listed: Enable Green room, Enable multilingual speech recognition, Show meeting info on join screen.
  - No watermark rows and no end-to-end encryption. The meeting policy isn't why: the tenant's Global policy already has AllowWatermarkForScreenSharing and AllowWatermarkForCameraVideo True, according to the test-infra agent. A test-only "OST-TEST watermark" policy granted to test2 on 2026-12-14 reads back identical to Global. Still to find: whether Teams offers watermarks for a Meet now at all (or only for scheduled meetings), and Teams' own gate in its meeting-options code, before the next try.

- Teams 26334's Meeting options form comes from the service. Its client chunks (calling-meeting-options-form, meeting-options-app, meeting-options-panel, on Microsoft's CDN) hold no watermark, green-room or verify-info keys or labels, only MeetingOptions GraphQL fragments. So the service decides per meeting which rows show. Next try: a meeting scheduled by test2 from its calendar (not a Meet now), opening its Meeting options, to see whether the watermark rows appear there.

- 2026-12-17 02:12 UTC, OST only (int build in testpc2's WSL, as ost-test2 with Teams Premium): a meeting test2 scheduled ("OST watermark check (test accounts only)"), joined, then cancelled at 02:15.
  - Its options, as OST reads them in the call (callWindow.controlsOptions), carry the protection keys: WatermarkVbssEnabled and WatermarkVideoEnabled (both false; pattern "tiled", opacity 30), MeetingEndToEndEncryption, PreventScreenCapture, IsCopyRestrictionEnforced and DetectSensitiveContentDuringScreenSharing (all false), and EnableMeetingBranding true with AppliedMeetingTheme (the tenant's test theme).
  - So a scheduled meeting can carry a watermark. Next try: turn WatermarkVbssEnabled and WatermarkVideoEnabled on for a test-only scheduled meeting, then join it from Teams (which enforces it) and from OST (which can't), side by side, for AC #1 and #2.

- s32, 2026-12-17 09:35-09:42 UTC, live with test accounts only. Teams desktop 26304.1215.5447.8183 (logged) on testpc2 as ost-test2. OST: a harness build of main plus the meeting theme branch in testpc2's WSL, as ost-test3.
  - OST scheduled "OST watermark check (test accounts only)", joined it as organizer and turned both watermarks on through the meeting's own options (applyMeetingOptions: WatermarkVbssEnabled and WatermarkVideoEnabled true; read back true, pattern "tiled", opacity 30). No tenant or policy change. The meeting was cancelled at the end.
  - The join answer then carries `waterMarkCapability: {anonymousUsers: "WatermarkWithDisplayName", enabledForVbss: true, enabledForVideo: true, vbssSettings/videoSettings: {opacity: 30, pattern: "Tiled"}}` in meetingDetails.meetingCapability. It has no `watermarkScreenShareEnabled` or `watermarkVideoEnabled` keys (0 in the run's log).
  - OST's pre-join, reopened after OST left: Teams' alert for a client that can't apply a watermark, "You won't see meeting video. A watermark will be applied, which isn't supported on the Teams platform you're using." (alert watermarkUnsupported).
  - Teams desktop, which enforces it: no alert on its pre-join and no watermark banner in the meeting; its Share button is enabled.
  - OST in the meeting: Share stayed enabled ("Share content"). The share rules (share_gate.rs) looked only for watermarkScreenShareEnabled / watermarkVideoEnabled, so `share.watermarked` was false while the capability's `watermark` was true. Fixed: MeetingShare::from_capability also reads waterMarkCapability's enabledForVbss / enabledForVideo, so Share is disabled with "Screensharing is unavailable for audio-only participants", as Teams does for a client that can't enforce the watermark. A test uses the live capability.
  - Still to see live: a Teams client that can't enforce the watermark (Teams desktop always can), for AC #1, and OST's disabled Share and its tooltip side by side with it, for AC #2.

- s34, 2026-12-17 12:40-12:52 UTC, with Teams web. Test accounts only, booked with test-infra.
  - OST: this branch's harness build in testpc2's WSL, as ost-test3. It scheduled "OST watermark check (test accounts only)" and turned both watermarks on through the meeting's own options (WatermarkVbssEnabled and WatermarkVideoEnabled read back true).
  - Teams web: Chrome 159.0.8154.107 on winpc, from test-infra, signed in as ost-test2 and in a signed-out copy.
  - OST's pre-join: alert watermarkUnsupported ("You won't see meeting video. A watermark will be applied, which isn't supported on the Teams platform you're using.").
  - OST in the meeting: Share disabled, with the tooltip "Screensharing is unavailable for audio-only participants" (shareGate {disabled: true, tip: audioOnly}). The meeting's share facts now say watermarked: true. Before this change (s32) Share was enabled.
  - Teams web signed in as ost-test2: Teams' "Join your Teams meeting" launcher, branded, then "Continue on this browser". Its branded pre-join shows no watermark alert. In the meeting there's no banner and Share is enabled.
  - Teams web signed out (anonymous): the pre-join also shows no alert. The meeting's waterMarkCapability.anonymousUsers is "WatermarkWithDisplayName", so a guest gets the watermark with their name.
  - So every Teams client available (desktop 26304 in s32, web, web as a guest) applies the watermark. None shows the experience of a client that can't. That experience exists only in Teams' code: the pre-join alerts watermarkUnsupported and watermarkAnonymous (meeting_options::prejoin_alert), and the share rule isScreenSharingDisabledForAudioOnly (share_gate.rs). OST, which can't apply a watermark, follows both live. That closes AC #1 and AC #2 (agreed with the coordinator 2026-12-17). Teams desktop's view of a watermarked stage (s32) shows no banner either.
  - The meeting was cancelled at 12:51:35 UTC with the event id from OST's own calendar list. The schedule result's id was refused by the test-run guard (Graph ErrorInvalidIdMalformed), which is tracked separately.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In a watermarked meeting OST now behaves as Teams does for a client that can't apply the watermark. Its pre-join shows Teams' watermarkUnsupported alert, and in the meeting Share is disabled with "Screensharing is unavailable for audio-only participants". The share rules used to look for keys a live meeting doesn't send; they now read meetingCapability.waterMarkCapability (enabledForVbss / enabledForVideo), as the pre-join alert already did. Checked live on 2026-12-17: s32 found the gap and s34 confirmed the fix. Teams desktop, Teams web and Teams web as a guest all apply the watermark themselves (no alert, Share enabled), so Teams' audio-only experience is followed from its code.
<!-- SECTION:FINAL_SUMMARY:END -->
