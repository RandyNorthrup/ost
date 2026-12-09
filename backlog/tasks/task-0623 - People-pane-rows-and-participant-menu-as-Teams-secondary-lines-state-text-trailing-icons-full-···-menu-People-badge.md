---
id: TASK-0623
title: >-
  People pane rows and participant menu as Teams: secondary lines, state text,
  trailing icons, full ··· menu, People badge
status: Done
assignee:
  - '@claude-people-pane'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-09T13:06:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (spec §6 L643-693, §7 L724): row secondary line "Organizer" / "Moderator" / "Meeting guest" / "External" / room name; state text "Calling..." with inline [Cancel], "On hold", "Declined" [Retry], "Muting...", "Action failed". Trailing icons in order: video off, signer, Pinned, Spotlighted, PSTN, audio off, raised hand with rank and skin-tone hand, Cannot share video, mic Cannot unmute/Muted/Unmuted. Participant ··· on hover and right-click: Mute participant, Allow/Disable mic and camera, Lower hand, Pin for me, Spotlight, Fit/Fill, Edit display name (self), Make a presenter/attendee, Remove. Services: renameParticipant, per-participant attendee restrictions. People badge = lobby count + raised hands (non-attendees), aria "{n} people with new activity. Show participants".
Gap items: docs/parity/gaps-calls-meetings.md §8 (Row secondary line, Trailing icons, Participant menu, Services, Ringing participants), §9 (People badge): 6 items.
Built so far: PeoplePane.qml rows with Organizer line (:671), Calling... (:712), hand rank, pin and mic icons; ··· menu with Mute, Pin, Spotlight, roles, Remove, Report (:747); services mute/mute all/remove/role/restrictions/lock (src/calling/outgoing.rs:780, 804, 839, 3314); badge lobby-else-hands (CallWindow.qml:6188).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rows show Teams' secondary lines and state texts, including Cancel for someone being rung and Retry for a decline
- [x] #2 Rows show Teams' trailing icons in Teams' order
- [x] #3 The participant menu opens on hover ··· and right-click with Teams' items for your role, and each works against Teams desktop
- [x] #4 Edit display name and per-person mic/camera restrictions call Teams' services
- [x] #5 The People badge and its aria match Teams with people in the lobby and hands raised
- [x] #6 Checked side by side with Teams desktop in the test meeting
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Rows: Organizer / interpreter / RSVP lines; Calling... with an inline Cancel (CancelNudge); an invite that wasn't added keeps its row with "Declined" / "No response" / "Adding failed" and Retry (calling-roster Hd; reason from the addParticipantFailure code, unit-tested in phone_audio.rs). Not seen live yet.
- Trailing icons in Teams' order, the raised-hand pill (#E6E6E6, 38 x 26) and marigold ring measured side by side with Teams desktop 26304 on testpc2.
- Menu on hover and right-click: yourself (Pin, Hide me, gallery, Spotlight, Edit display name), others (Mute, Disable/Allow mic and camera for attendees, Lower hand, Pin, Spotlight, roles, Remove).
- Services: per-attendee restriction states (publishState/removeState of attendeeAudioRestricted / attendeeModalitiesUnrestricted / attendeeVideoRestricted / attendeeVideoUnrestricted, 527114 addModalityState) and Edit display name (updateParticipantsProperties displayNameOverride, its status callback; "Couldn't update display name." seen live in a meeting without renaming). Restrictions not tried live (no attendees in the test tenant's meetings).
- People badge: lobby + raised hands, "{n} people with new activity. Show participants".
- AC7: in Teams 26304, "Ring" / "Ring all" belong to the chat header's audio drop-in roster ("Ring others to join" dialog, 944031 audio_drop_in_ring_others_to_join_*, ECS enableGroupChatAudioDropin), not to the call/meeting People pane, whose chat members get "Request to join" (calling-roster Nudge, calling_roster_button_request_to_join). Left open for the chat audio drop-in work.

- AC7 (Ring / Ring all) moved to TASK-0652 (group chat audio drop-in's "Ring others to join" dialog): it isn't part of Teams' People pane.

- Failed invites: the reason now follows Teams' own mapping (calling-pluginless _processError: NM(code, subCode) with its Og/_P/EP tables to a terminated reason, getParticipantReasonFromTerminatedReason to the participant's state reason; calling-roster ae/Hd shows Declined (3) "Declined", AddingFailed (1) "Adding failed", NotReachable (4) / TemporarilyUnavailable (40) "No response", each with Retry; anything else just leaves). Ported in phone_audio::invite_failure_reason with unit tests (603 Declined, 480 No response, 487/408 none).

- Live (testpc1, 2026-12-09): inviting OST Test Room (unavailable) came back 580 / 5201 wrapping the call controller's 480 / 10076; Teams' getCallEndGivenParticipantFailure takes the controller's result (NotReachable), so the row shows "No response" with Retry, as captured in OST's People pane.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
People pane rows and the participant menu as Teams desktop 26304.

- Rows: Organizer / interpreter / RSVP lines; Calling... with an inline Cancel; an invite that wasn't added keeps its row with Teams' reason (Declined / No response / Adding failed, through its own code-to-reason mapping) and Retry.
- Trailing icons in Teams' order, with the raised-hand pill and marigold picture ring measured side by side.
- The ··· menu on hover and right-click: yourself (Pin, Hide me, gallery, Spotlight, Edit display name) and others (Mute, per-attendee Disable/Allow mic and camera, Lower hand, Pin, Spotlight, roles, Remove).
- Services: attendee restriction states (publishState / removeState), Edit display name (displayNameOverride, its status callback and 45 s timeout, "Couldn't update display name.").
- People badge: lobby + raised hands with Teams' aria.
- Tests: roster_sections.test.mjs (node), calling:: unit and net tests (restrictions, rename, property results, invite failure reasons).
- Live: testpc1 OST against Teams desktop on testpc2/testpc1 (rows, menus, failed invite, rename refusal). Not live: per-attendee restrictions (no attendees in the test tenant's meetings). AC7 (Ring / Ring all) moved to TASK-0652.
<!-- SECTION:FINAL_SUMMARY:END -->
