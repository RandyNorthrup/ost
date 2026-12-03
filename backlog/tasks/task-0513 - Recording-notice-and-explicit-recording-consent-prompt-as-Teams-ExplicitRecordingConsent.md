---
id: TASK-0513
title: >-
  Recording notice and explicit recording consent prompt as Teams
  (ExplicitRecordingConsent)
status: Done
assignee:
  - '@claude-rec513'
created_date: '2026-12-03T17:45:00Z'
updated_date: '2026-12-03T22:04:00Z'
labels:
  - calls
  - meetings
  - privacy
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0501 research. When recording or transcription starts, Teams shows every participant a recording notice (with the tenant's privacy link, or the organization's custom notification text). With the meeting policy ExplicitRecordingConsent ("Require participant agreement for recording and transcription"), participants are muted with camera and share off until they agree: Yes / No, where No leaves them view-only, and the person who starts it is consented automatically (docs/parity/meetings.md:111,602; docs/parity/calls.md:414).

OST shows only the recording indicator in the call header (CallWindow.qml recordingState and its tooltip) and the "will begin when the meeting starts" notice. It has no "recording has started" notice and no consent prompt, and it doesn't read ExplicitRecordingConsent.

Built so far: the recording indicator, the recorder processing state (src/calling/roster.rs processing_updates) and the waiting notice; nothing of the notice or the consent gate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When recording or transcription starts (or OST joins a meeting already being recorded), OST shows Teams' recording notice with the privacy link (or the custom text), measured against Teams on testpc1
- [x] #2 With ExplicitRecordingConsent on, OST keeps the mic, camera and share off until the user agrees; turning any of them on asks Yes / No as Teams does, and No leaves the user view-only
- [x] #3 The user's consent is sent to the meeting as Teams sends it, and the starter is consented automatically
- [x] #4 Tests cover the policy read, the notice and the consent gate; a live two-account meeting (test accounts only) shows parity with Teams desktop on testpc1
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304 bundles (linuxlt ~/teams-26304): ExplicitRecordingConsentMixin (527114), recording alerts text helper, CallingRecordingConsentDialog (818798), mic button gate (unified-bar-container-manager), string keys (calling namespace).
2. Turn the policy on in the test tenant for a test organizer only (custom meeting policy), to measure live.
3. Engine: src/calling/recording_consent.rs (details, own consent, publishState body, notice text); OutgoingCall keeps the state and publishes Yes/No.
4. Desktop: backend properties (notice, consent required), gate in toggle_mute/toggle_camera/share, stop AV when required, recording_consent invokable; QML RecordingConsent.qml (notice + Yes/No prompt), ConfirmDialog richBody.
5. Live: Teams desktop testpc1 (organizer, starts/stops recording), Teams testpc2 (OST Test 2 attendee reference), OST test3 on linuxlt (--join-recording-consent harness).
6. Clean up: delete meeting and recording, remove the test policy.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (Teams 26304 bundles, linuxlt ~/teams-26304):
- Policy state: call.meetingDetails.recordingConsentDetails.{explicitRecordingConsentEnabled, consentActivelyRequired} (527114 ExplicitRecordingConsentMixin).
- Consent sent with call.publishState({type: consentToRecording | denyConsentToRecording, level: User, content: "{}"}); isSelfConsented = our participant has a consentToRecording published state. Prejoin answer goes into the join request's published states (enableExplicitRecordingConsentForPrejoin).
- When consentActivelyRequired turns true and not consented: _stopAVOutput (stop video, stop screen/content sharing, wait 5 s for server mute else mute locally).
- Mic button with shouldShowRecordingConsentDialog opens CallingRecordingConsentDialog: "Do you agree to the use of your audio and video?" / "By unmuting, turning on your camera, or sharing your screen, you agree to allow your content to be processed for features like recording, transcription and Copilot." + Privacy policy, Yes / No; Yes -> consent, wait for server unmute, then unmute.
- Notice (simplified recording UFD text helper): title "Recording and transcription" etc.; text "Started by {name}." + consent part (implied / "You must agree to be included. To continue, unmute, turn on your camera, or share your screen." / "You've agreed to be included.") + Privacy policy link.
- Tenant: the admin center offers "Require participant agreement for recording, transcription, and Copilot" in meeting policies; a custom policy "OST recording consent test" with it On was created and assigned to ost-test1 only (2026-12-03), to be removed after the live check. Teams PowerShell device login needs Randy's Authenticator approval, so the admin center (already signed in) was used.

Live run 1 (2026-12-03, meeting "OST TEST 513 recording consent" organized by ost-test1 with the consent policy; Teams testpc1 = ost-test1 starter, Teams testpc2 = OST Test 2, OST = OST Test 3 on linuxlt):
- Join response: recordingConsentDetails {explicitRecordingConsentEnabled: true, consentActivelyRequired: false}; on Start recording a conversation update flips consentActivelyRequired to true and the meeting server-mutes attendees.
- Teams starter: "First we'll need everyone to agree" (Cancel / Continue) before the start dialog; its notice "Started by You. AI uses meeting data to generate content. We've asked everyone if they'll agree to be included. Privacy policy."
- Teams attendee (testpc2): "Recording, transcription, and AI" / "Started by OST Test 1. AI uses meeting data to generate content. You must agree to be included. To continue, unmute, turn on your camera, or share your screen. Privacy policy." Camera -> "Do you agree to the use of your audio and video?" (No / Yes); No kept the notice asking.
- The live strings come from Teams' current web build (service-worker cache, teams-modular-packages), not the installed 26304 bundles: the notice is composed from parts (V$ text helper: initiator, AI sentence when meetingCapability.isRecapEnabled, consent part, "Privacy policy." link).
- OST: notice shown, muted by the gate, mic -> prompt -> No (denyConsentToRecording published, still muted), camera -> prompt -> No, mic -> prompt -> Yes (consentToRecording published; unmute link 202; unmuted; notice "You've agreed to be included."). The meeting does not lift its server mute by itself after consent; unmuting asks for it, so OST no longer waits for a server unmute.

Live run 2/3 (same meeting, fixed build):
- OST joining while OST Test 2's recording ran: notice "Recording, transcription, and AI" / "Started by OST Test 2. AI uses meeting data to generate content. You must agree to be included. To continue, unmute, turn on your camera, or share your screen. Privacy policy." (link aka.ms/teamsprivacy, Teams' default without a tenant privacy statement); muted by the meeting; No, No, then Yes -> "You've agreed to be included.", unmuted.
- OST starting its own recording: "First we'll need everyone to agree" -> Continue -> start dialog -> recording runs; OST's notice "Started by You. AI uses meeting data to generate content. We've asked everyone if they'll agree to be included. Privacy policy."; Teams on testpc2 then showed "Started by OST Test 3. ... You must agree to be included ..." and gated its user. OST stopped it again.
- The AI archive wording ("will create meeting memory") is behind Teams' ECS enableCruxAiArchiveUFD, off for this tenant; OST reads that flag.
- Teams names a starter who left (people lookup); OST now looks such names up (people_names_json).
Cleanup: the meeting was deleted (delete_event), its four recordings deleted from ost-test1's OneDrive and purged from the recycle bin unviewed (linuxlt's real mic was on during the run), the test policy unassigned and deleted. Transcripts stay with the meeting's artifacts (no API used to delete them).
Not covered live: Share gated by the prompt (same gate as mic/camera, untested on linuxlt's portal), consent off (unit tests only), the prejoin consent Teams can send in the join request.

Codex round 1 (PR #204): Share from camera gated too; the dismissed notice resets when the recording stops; the dialogs escape the privacy link. CI QML text-format lint: rich bindings listed.

Codex round 2: the consent dialogs' No / Yes are keyboard-operable (Tab, Enter/Space, accessible press action, focus ring; Yes has focus on open).

Codex round 3: sharing rechecks consent right before media starts (a recording may start while the picker is open: ConsentNeeded asks instead), and the prompt carries the chosen source (share:screen / share:window / share:any) back to start_share after Yes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now shows Teams' recording notice and enforces the explicit recording consent (ExplicitRecordingConsent) as Teams does.

Changes:
- src/calling/recording_consent.rs: reads meetingDetails.recordingConsentDetails (explicitRecordingConsentEnabled, consentActivelyRequired) and meetingCapability (isRecapEnabled, AI archive), our consentToRecording / denyConsentToRecording state from the roster, builds the publishState body, and composes the notice the way Teams' current web build does (who started it, the AI sentence, the agreement part, "Privacy policy.").
- OutgoingCall keeps the consent state (join + updates) and publishes Yes / No on the publishState link.
- Backend: call_recording_notice / call_recording_consent_required / call_recording_consent_enabled; mic, camera and Share are gated (recording_consent_asked); when consent becomes required the camera and sharing stop and the mic mutes; recording_consent(agree, action) sends the answer and then does what was asked; starters who left are named by lookup; Teams' default privacy link (aka.ms/teamsprivacy).
- QML RecordingConsent.qml: the notice card, "Do you agree to the use of your audio and video?" (Yes / No) and the starter's "First we'll need everyone to agree" (Cancel / Continue) before Start recording / Start transcription, measured against Teams.
- Harness --join-recording-consent; spec section 1.8d2; Teams string ids in ids.json.

Tests: 7 unit tests in calling::recording_consent; live: a meeting between ost-test1 (Teams testpc1), OST Test 2 (Teams testpc2) and OST Test 3 (OST on linuxlt) with the policy on, recordings started and stopped by Teams and by OST.

Tenant: the policy can be turned on (custom meeting policy); it was created for the check and deleted afterwards, with the meeting and its recordings.

Not covered live: Share's prompt (same gate), consent off (unit tests), prejoin consent in the join request.
<!-- SECTION:FINAL_SUMMARY:END -->
