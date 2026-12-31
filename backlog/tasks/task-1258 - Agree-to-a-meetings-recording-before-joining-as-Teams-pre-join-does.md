---
id: TASK-1258
title: Agree to a meeting's recording before joining, as Teams' pre-join does
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-27T03:09:00Z'
updated_date: '2026-12-28T12:17:00Z'
labels:
  - calling
  - feature
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a meeting needs everyone's agreement to its recording or transcript, Teams' pre-join screen lets you agree before you join, so you join with your mic and camera ready. OST's pre-join has no way to agree yet: you agree only after joining, when you unmute, turn on your camera or share. Measured 2026-12-26: a person waiting in a meeting's lobby while a transcript ran already had the meeting's consent details in OST (consent enabled and required in every read over 4 minutes), and OST showed nothing until they were let in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's pre-join offers the agreement when the meeting needs it, worded and placed as Teams' pre-join, and joining with it agreed opens the mic and camera as chosen
- [ ] #2 Joining without agreeing keeps the mic, camera and sharing off until the agreement, as now
- [ ] #3 A test covers both ways; the pre-join is compared with Teams' on a meeting that needs agreement
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Teams' side is read from its web client's code (26334, 2026-12-28), not run; every point marked "live" is still to be read there. OST's side is main with #1139, plus the port that gives a recording consent change to a call of ours that isn't the one shown (the pre-join's call is one). The build starts once both are on main.

What Teams' pre-join does
- Nothing pops up by itself. While the meeting needs agreement and you haven't agreed, its mic and camera switches go off and stay off, each with a note: "We've muted your mic. If you unmute, your audio might be used to enable certain features." and "We've turned off your camera. If you turn it on, your video might be used to enable certain features."
- Turning the mic or the camera on then asks "Do you agree to the use of your audio and video?" (the same question, text and Privacy policy link as in the meeting; Yes and No). Yes turns on the switch that was pressed. No leaves it off, and the next press asks again.
- Nothing is sent before Join now: the answer is kept with the pre-join's call and goes out inside the join itself, as one of our published states (agreed or not agreed). Never asked: nothing about it is sent.
- The recording starts while the pre-join is open: the switches go off then. It ends before joining: the switches are free again, and an agreement already given still goes with the join. Another meeting or account is another call and starts without an answer.
- In the lobby the same switches ask the same question, and the answer is sent at once.

Rules here
- Agreeing is only ever the person's own press on Yes. No saved setting, no default, no answer carried over from another meeting, account or pre-join.
- Neither the mic nor the camera of the call opens before the meeting shows OUR agreement for that call: our own participant's published state in the join's answer, the participant list or a roster update. That the join was accepted isn't enough.
- In doubt it goes as after joining today: joined with mic, camera and sharing off, and the question comes with the first press in the meeting.

Steps (one commit each, each with its tests)
1. Engine: the answers a join carries (JoinAnswers) get the recording answer (agreed, not agreed, none), put among the published states of both joins, the pre-join's call and a fresh one, beside the pre-meeting consent's. Each state has its own sequence number, and what the call publishes later counts on from there.
2. Desktop: the pre-join is told whether its call needs agreement, when the call is up and at each change of it. The answer is kept with its pre-join page, meeting link and account; it goes when the page closes or another opens, and a join of anything else doesn't take it. Join now with agreement needed joins muted; the mic and camera chosen wait. When the meeting shows our agreement, they open the way a press in the meeting opens them (toggle_mute, toggle_camera, with all their checks). Not shown within 10 seconds, or the mic or camera pressed meanwhile: nothing opens by itself any more. A fresh join (the pre-join's call is left after its minute, or never came up) goes the same way, from its own answer.
3. Pre-join window: the consent dialog of RecordingConsent.qml becomes a file of its own that both windows use. All ways to turn the mic or camera on ask first: both layouts' mic switch, the camera switch, the mute in the device list, the camera list, an avatar as your video. The notes on the switches. What the consent turned off isn't saved as your choice for the next pre-join.
4. Lobby: its switches ask with the same dialog, and the answer is sent at once, as after joining (measured 2026-12-27: Yes counts there and the mic opens).
As today, without a question before joining: Meet now in a channel, Add this device, Preview as Attendee, Rejoin.

Tests, each red without its line
- The join's body with agreed, not agreed and no answer, alone and together with the pre-meeting consent and a CAPTCHA; the numbers; no answer leaves the body as it is now.
- Agreed: mic and camera closed until our own state is there, then open as chosen, once. Someone else's state, another call's, or none in 10 seconds: closed, and the first press asks.
- Not agreed and never asked: closed after joining, the first press asks, sharing too.
- The recording starts and ends while the pre-join is open; before the pre-join's call is up; after its minute.
- The answer doesn't outlive its page, meeting or account, and a join from elsewhere meanwhile doesn't take it.
- QML: no question without a press; Yes, No, asked again; each way to turn mic and camera on; the notes; the saved choices untouched.

Live (test accounts, a transcript only, silent sound devices)
- Teams' pre-join on a meeting that needs agreement: the switches, the notes and the question, read and compared with OST's in Light, Dark and High contrast. No answer is given in Teams; what closing the question without one does is read.
- OST: agreed before joining (how soon the meeting shows our state, then mic and camera open), not agreed, never asked; the transcript started while the pre-join is open; from the lobby.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-28), not yet looked at live:
- Engine: a join carries the pre-join's answer (agreed, not agreed, none) among its published states, the preheated join and a fresh one alike.
- Desktop: the pre-join hears from its own call whether agreement is needed; the answer stays with that page, meeting and account. Joined with agreement needed, the call starts muted; the mic and camera chosen open once the meeting shows our agreement, as a press opens them. Not shown within 10 seconds, or anything pressed meanwhile: nothing opens by itself.
- Pre-join: Teams' two notes and its question, with every way to turn the mic or camera on asking first. The question is one file with the meeting's (RecordingConsentDialog.qml).
- Lobby: the same question for the waiting call, answered at once; its mic switch follows what was last asked there.
- Tests: the join's body, the answer's life, the wiring, the pre-join's window with keys and clicks (tst_prejoin_recording_consent.qml) and the lobby's switch (lobby_mic_switch.test.mjs).
Open: the look at Teams' pre-join and OST's side by side on a meeting that needs agreement (criteria 1 and 3).

Two cases decided:
- Agreement was needed at Join now, and the recording ends before the meeting shows ours: the mic and camera stay off after the 10 seconds, though nobody needs the agreement any more. In doubt they stay off; the next press opens them without a question.
- A Yes in the pre-join, then the recording ends and a new one starts before Join now: OST doesn't ask again and sends that Yes with the join, as Teams' code reads (26334: the answer stays with the pre-join's call). Read, not measured: it is on the list for the live look.

While the mic agreed to waits:
- Every mute ends its wait and leaves the call muted: the window's button and the key (a press turns over what the screen shows), the lobby's switch, a headset's button, switch or gain, a room's remote, the phone that takes the audio, and the meeting's mute. Only an unmute goes towards open. A camera chosen still waits.
- The meeting's mute reads the same whoever caused it: the roster has the mute and its version, not who muted. So the mic opens by itself only in a meeting that hasn't muted us, and never asks it to lift its mute; otherwise it takes one press, without a new question. Whether a meeting mutes a joiner whose agreement came with the join is on the list for the live look.

- A headset is told that the mic is on from the join until that mic is open or stays shut, so it hears no mute that nobody asked for. In the meeting its button is a mute meanwhile, while a press in the window, which shows the mic off, is an unmute.

Runs on 2026-12-28 on a cloud machine, before the rebase onto main: ost-desktop 1872 tests, teams-cli 5261 and ost-vfx 156, the audio-only build's call tests, all 336 QML test files and the node tests, none failed. 27 faults put in on purpose in the mutes' and the headset's part, each found by its own tests and no other test red. Criteria 1 and 3 wait for the live look.
<!-- SECTION:NOTES:END -->
