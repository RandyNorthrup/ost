---
id: TASK-1157
title: >-
  The lobby's mic switch shows on while recording consent keeps the waiting call
  muted
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-25T14:49:00Z'
updated_date: '2026-12-31T10:30:00Z'
labels:
  - calling
  - audio
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex P2 on #981 (TASK-1146 follow-up). In a meeting lobby where recording consent is already required, turning the lobby's mic switch on calls mute_to(false), which only emits recording_consent_asked and returns; nothing in the pre-join window listens (RecordingConsent.qml lives in the call window, not created in the lobby). lobby_mic still answers true, so the switch shows on and the window keeps it as the join's mic, while the call stays muted, through admission too. Nobody is heard: the mic stays shut; only the switch shows the wrong state, and the call window shows the call muted once admitted.

It needs the consent details on the call while it waits in the lobby: they come only through call events (backend.rs, recordingConsentDetails / meetingCapability on slot.outgoing, not gated on the lobby); the lobby's join answer carries none. Whether Teams sends them to a participant in the lobby is not measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Whether Teams sends a meeting's recording consent details to a participant waiting in its lobby is measured live and noted
- [x] #2 When consent is required while waiting in the lobby, the lobby's mic switch never shows on while the call stays muted: it stays off, or the wish is kept and consent is asked once admitted
- [x] #3 A unit test and a red drill by name
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. On main (#1006, merged 2026-12-26 01:41 UTC): #2 the lobby's mic switch never shows on while recording consent keeps the call muted, and #3 its test and red drills (calling_logic::tests::recording_consent_holds_the_lobby_switchs_unmute).
2. Open: #1, whether Teams sends a meeting's recording consent details to a participant waiting in its lobby, measured live.
3. Where: leg B of slot cb1226t (2026-12-26 11:00-12:16 UTC, testpc1): test1's OST organizes a meeting with the lobby set to OrganizerOnly and explicit consent on, test3's OST waits in the lobby, and its log shows whether consent details arrive before admission.
4. Done when #1's answer is noted with its run; if the details do come in the lobby and OST then behaves other than #2 says, that is fixed on main first.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (on task-1157-lobby-consent, 69ee64710 and this record): the lobby's mic switch never shows on while recording consent keeps the waiting call muted. An unmute the consent holds back puts the switch back off (lobby_mic answers "held"; Main.qml's lobbyMicSwitched), and nothing is asked or recorded as asked. The other order (the switch on first, the consent after): the consent's mute turns this call's lobby switch off (Main.qml's lobbyConsentMutes, on callRecordingConsentRequiredChanged, not a click) and sets the switch's last ask to muted (calling_logic::lobby_ask_on_consent in show_recording_consent), so after the consent goes again a later "on" is an unmute with its checks; lobby_mic_with_consent holds every unmute of this call while consent is required (AsIs too) as a second guard.

Not only the lobby: an unmute still on its way when a meeting starts asking for recording consent could open the mic of someone who hadn't agreed (mute_to(false)'s task checked only its mute turn, and show_recording_consent muted only when the window showed the call unmuted). Fixed here: when consent becomes required the call is muted always, as the newest mute turn, so an older unmute's task does nothing and one that already ran is shut again. In plain words: if you unmute at the moment a meeting starts asking for recording consent, you stay muted until you've agreed.

Answers from the code (coordinator, 2026-12-25): (1) the other order was the same fault by another route, fixed as above; (2) what Teams shows when the switch goes back off: not measured in Teams.

Test: calling_logic::tests::recording_consent_holds_the_lobby_switchs_unmute (the hold in every case, the chain switch on -> consent mutes -> consent gone -> switch on gives Set(false), and the backend's and window's code). Proof at 69ee64710: clippy run 51857634085 green; harness-tests base run 51864109101 BASE OK (5654 ran, 0 failed). Drills (filter calling_logic::tests), each RED at its own assert in that test:
- e1 no consent hold, run 51868663934: backend_calling_logic.rs:514 (Set(false) held).
- e2 the window doesn't put the switch back, run 51868807686: :557 (lobbyMicSwitched's "held").
- e3 the window doesn't follow a later consent, run 51869074311: :618 (onCallRecordingConsentRequiredChanged).
- e4 the old Set(false)-only hold, run 51871430793: :526 (AsIs held).
- e5 the lobby's ask not reset on consent, run 51872029928: :570 (ask Some(true)).
- e6 the old "mute only when shown unmuted", run 51872119662: :591 (mute_to(true) always).

#1 stays open: whether Teams sends a meeting's recording consent details to a participant waiting in its lobby is measured in the cb1226 slot (2026-12-26 01:30 UTC, leg B).

#1's meeting, proven 2026-12-26 03:03 UTC (bpath4.sh, out-0300): as test1, backend.createEvent(subject, start, end, "", true) → found in calendarBackend.calendarJson (id, join_url) → calendarAction eventOptions (EveryoneInCompany) → setEventOptions {AutoAdmittedUsers: "OrganizerOnly"} → read back OrganizerOnly → backend.deleteEvent(id), a new calendar read without it. Graph's onlineMeetings route was refused (403) for this account. #1 itself (consent asked in the lobby, the unmute held) still needs a live slot.

Live 2026-12-26 22:50–23:06 UTC (slot cb1226t3, two OSTs in testpc1's WSL; the organiser's meeting needs everyone's agreement to its recording or transcript; a transcript running):
- Waiting in the meeting's lobby, OST already had the meeting's consent details: consent enabled and required in all 18 reads over 4 minutes (first 22:55:35); the join answer said so.
- OST showed nothing in the lobby while the person pressed nothing; the notice ('…You must agree to be included…') came once they were let in (22:59:57; the transcript's details reached OST 22:59:54).
- From the code (main 3e65df624): unmuting in the lobby opens OST's question 'Do you agree to the use of your audio and video?', and Yes publishes the agreement at once; whether the mic then opens in the lobby is read live in cb1227l.
- OST's pre-join has no way to agree before joining (Teams' has); that has its own task.

Live 2026-12-27 16:05-16:18 UTC (slot cb1227l, two OSTs on testpc1, silent sources only; the organiser's meeting needs everyone's agreement, a transcript running; one run). As a guest waiting in the lobby:
- Unmuting opens OST's question there. No keeps the call muted, tells the meeting "not agreed", and the next unmute asks again.
- Yes tells the meeting "agreed" at once, and the microphone opens while still in the lobby (open at both reads, the last 15 s after Yes). The meeting did not mute it.
- Once let in, the question did not come a second time (0 of 6 reads over a minute).
- Not measured: the lobby's own switch in this state (the call's unmute was used), and whether an unmute from the lobby stays after admission (this run joined with "mute on join" set, which mutes again when let in).
So #1 is answered: yes, a waiting participant already has the consent details (cb1226t3 above, and again here).

Closed 2026-12-31: #1 was answered by two live runs (2026-12-26 and 2026-12-27, above), #2 and #3 are on main since #1006. Not measured, and not part of the criteria: the lobby's own switch while the question is open, and an unmute from the lobby kept after admission. Agreeing before joining, as Teams' pre-join offers, has its own task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
While a meeting's recording consent keeps you muted in its lobby, the lobby's microphone switch no longer shows on: an unmute the consent holds back puts it off again, and a consent that comes later turns it off. On main since #1006. Teams does send the consent details to someone waiting in the lobby (two live runs), and the question is asked there. Test: recording_consent_holds_the_lobby_switchs_unmute, red with each of six deliberate faults.
<!-- SECTION:FINAL_SUMMARY:END -->
