---
id: TASK-0642
title: >-
  Meetings as Teams: view-only overflow, follow mode, tenant policy gates,
  presenter role limits and hidden attendee names
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T01:06:00Z'
updated_date: '2026-12-12T01:59:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams: a meeting over capacity admits extra attendees view-only (streamed); follow mode (Following section, Unfollow) for town hall/webinar; the client honours tenant meeting/calling policies (AllowIPVideo, ScreenSharingMode, allowTeamworkReactions, etc.) by hiding or disabling controls (docs/parity/calls.md §27, meetings.md §18, §26, §32; spec call-and-meeting-window.md §1.4).
Gap items: docs/parity/gaps-calls-meetings.md §22 (2 items: webinar/town hall extras, policy gates); §8 (2 items: role limits; hidden attendee names and compliance-recording notice).
Built so far: webinars and town halls (TASK-0184, TASK-0217, TASK-0227), meeting reactions option (src/calling/ubar.rs:865), calling policy reads (src/api/preferences.rs; TASK-0354), recording consent (TASK-0513), E2EE policy (TASK-0146).

Also (docs/parity/meetings.md §8-9; spec §6 L627): LimitPresenterRolePermissions restricts what presenters can do; maskIdentitiesForRole hides attendee names from attendees; a compliance-recording bot shows its notice. Built: co-organizer role and role changes (desktop/qml/CallWindow.qml:558, src/calling/outgoing.rs:839).

Priority from the gap list: P3. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Joining a full meeting gives Teams' view-only experience
- [ ] #2 Follow mode and Unfollow work as Teams
- [ ] #3 Camera, Share and Reactions are hidden or disabled with Teams' reasons when the tenant policy disallows them
- [ ] #4 Presenters' controls follow LimitPresenterRolePermissions as in Teams
- [ ] #5 With hidden attendee names on, an attendee sees names masked as Teams shows them
- [ ] #6 A compliance-recording bot in the call shows Teams' notice
- [ ] #7 Tests cover the policy reads; live comparison with Teams desktop where a test policy can be set
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 research (bundles on testpc2 ~/pp-ta; strings resolved from calling/broadcast locale keys) and what the test tenant can produce (2026-12-11):
- AC #1 view-only overflow: the service alone decides (our endpoint appears in the roster as stream/streamLobby; Teams then calls configureStreamingMode, as OST does for town halls). Full meetings refuse with 413 ("This meeting is full" / "Try contacting the organizer for help."). Capacity is 1000 interactive (300 on Business plans) and the tenant has 4 accounts, so neither can be produced. Built: the full-meeting screen (413, not the lobby's 5807) and the view-only notice ("For this event, attendee mics and cameras are turned off by default.", broadcast:k6yikrufa) on a streamed non-event meeting. Not built: the organizer's View Only Attendees section (participantCounts.overflowAttendees).
- AC #2 follow mode: Teams' follow mode is joining an RSVP'd meeting silently (joinOptions.isFollowMode; Unfollow replaces Leave), gated by ECS enableMeetingFollowMode, false in Teams' prod config. This tenant's ECS reply (OST's cached ecs-test2/ecs-test3.json, TeamsNorthstar) doesn't set it, so Teams desktop doesn't offer it here, and neither does OST: N/A.
- AC #4 presenter limits: meetingCapability.isPresenterCapabilitiesReduced (ECS enablePresenterCapabilitiesReduction, client capability 8192, which OST advertises). It comes from the tenant-wide Set-CsTeamsMeetingConfiguration -LimitPresenterRolePermissions, which is PowerShell only (the MicrosoftTeams module isn't on the test PCs and its sign-in needs Randy's Authenticator) and would change every test account, so not produced. Built with unit tests: Mute all, attendee mic and camera restrictions, Lower all hands, Lower hand and Mute participant hidden for such a presenter.
- AC #5 hidden attendee names: meetingCapability.maskIdentitiesForRole plus details.nonMaskedDisplayName; the strings are "Attendee", "Attendee (You)", "Attendee ({{unmaskedName}})" and the join alerts. A regular meeting's options (meeting_options on a test meeting organized by ost-test2, 24 options) don't include MaskIdentitiesForRole, so it can't be turned on here. Built with unit tests.
- AC #6 compliance recording: detected from a 28: bot endpoint's __platform.recording.compliance {state, targets}. Producing it needs a registered recording bot application plus a CsTeamsComplianceRecordingPolicy, which the tenant doesn't have. Built from fixtures with unit tests: the banner variants (calling_alertComplianceRecording*) and the indicator's "Recording required by org policy for N participants: ...".

- AC #3/#7 absent keys, as Teams 26304 reads them (the middle tier leaves a meeting-policy switch that's off out of the effective policy, seen with OST-TEST-0642 temp on ost-test3): allowIPVideo and allowMeetingReactions are policy settings with no defaultValue read for truth (camera disabled by admin, React off): absent = off. screenSharingMode, ipAudioMode and ipVideoMode come from MeetingPolicySettingsStore whose defaults fill an absent one (EntireScreen, EnabledOutgoingIncoming). The meeting's allowTeamsMeetingReactions is !!value for a work account (absent = off), and on unless false for a personal account in a teams.live.com meeting. isPresenterCapabilitiesReduced and maskIdentitiesForRole: truth, absent = off. The last meeting policy fetched is cached per profile and stands in when a fetch fails; with none ever fetched, the gates are Teams' fallback (video and reactions off, entire screen, IP audio and video on). The pre-join camera switch is off and disabled with Teams' reason when video is off by policy.
- AC #3/#7 live check (2026-12-11/12, Randy-approved test policy "OST-TEST-0642 temp" on ost-test3: Video conferencing off, Screen sharing Single application, Reactions off; created, assigned, unassigned and deleted, read back): OST as ost-test3 in a meeting ost-test3 organized (its AllowTeamsMeetingReactions false) read videoAllowedByPolicy false, screenSharingMode SingleApplication, allowMeetingReactions false; the pre-join camera switch was off and disabled, the bar's Camera disabled with no React, and the share tray's Screen tile dimmed with Window available (--prejoin-review=policy). The Teams desktop side couldn't be signed in as ost-test3 on testpc1 (ost-signin couldn't drive Teams' add-account sign-in), so its evidence is Teams 26304's source: the camera's disabled reason `$5` (`!l` -> calling_video_disabled_by_admin) and the pre-join toggle (`disabled:!u||…`), useMeetingReactionsEnabled (`X!=null?!!re:…!!R`) with 527114 allowMeetingReactions, and ScreenSharingService's isDesktopSharingAvailable (`==="EntireScreen"`) and isAppSharingAvailable (`!=="Disabled"`). The Teams side can be compared next time a test policy is approved.
<!-- SECTION:NOTES:END -->
