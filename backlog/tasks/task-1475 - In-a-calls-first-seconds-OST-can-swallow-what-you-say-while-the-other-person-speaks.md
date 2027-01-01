---
id: TASK-1475
title: >-
  On headphones, what you say in a call's first seconds can be swallowed while
  the other person speaks
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2027-01-01T06:37:00Z'
updated_date: '2027-01-01T06:57:00Z'
labels:
  - calls
  - audio
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When both people speak in the first seconds of a call, whole words of one of them can be missing for the other. After about six seconds it stops, and one person speaking alone loses no whole second. It was seen with two OSTs against the mock services, with made-up voices and no echo between loudspeaker and microphone (as with a headset): with echo cancellation on, 5 of 16 directions lost at least one whole second (3 % or less of its level was sent); with it off, 0 of 16.

The cause is WebRTC's echo canceller as OST sets it up (src/calling/native/apm.cpp): until it has heard the far side for a while, it takes for granted that all of it comes back into the microphone, and takes that much away from your voice. The same library without OST shows it: of 12 pairs of voices, 5, 7 and 3 lose the first, second and third second. This is WebRTC's default, so earlier versions behave the same way as far as their settings say; not measured there.

Lowering that first assumption (the library's own tuning "low early and late reflections default gain") gives 0 of 12 in every second, but it lets more of a real echo out at the start. With an echo 40 ms late, about four times as much is left in the first second (worst of 12 voices), and the same as today from the second one on. With an echo as loud as the voice and 150 to 200 ms late (a loudspeaker at full), it is more in the second one too (median 200 and 384 instead of 38 and 52, of about 2000). So it can't just be switched on for everybody: with headphones, where no echo comes back, it costs nothing; for loudspeakers it isn't the answer.

This task is the headphones' half: there the lower assumption costs nothing. A loudspeaker stays as it is and has a task of its own.

Known and accepted: loudspeakers plugged into the headphone jack count as headphones, as the port says so and nothing else tells. The other side can then hear a little of themselves for up to two seconds at a call's start, once.

Not known: how Teams' own sound engine behaves here.

Separate, not part of these criteria: with noise suppression on, the first second after the microphone starts goes out quieter, also when one person speaks alone (a share of 0.08 to 0.33 instead of 0.47 in 4 calls).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On headphones (no echo), two people speaking at once from a call's first second: of 12 pairs of made-up voices no second goes out at under 0.3 of the level it has when the other one is silent (today 5, 7 and 3 of 12 in the first three seconds).
- [ ] #2 On a loudspeaker nothing changes: an echo of a tenth, half and one and a half times the played voice, and one as loud as it and 100, 150 and 200 ms late, is cancelled as today in every second.
- [ ] #3 The same in the real program, two OSTs against the mock services with a headset as the speaker: in 16 directions no second is lost.
- [ ] #4 What the system calls a headset or headphones, a headphone jack in use and a USB device that describes itself as nothing else count as headphones, every other speaker as a loudspeaker; it is checked when a call begins, and a running call follows a change OST hears of.
- [ ] #5 Tests in OST's own suite hold #1, #2 and #4, and are red when the change is taken out.
- [ ] #6 It works with both lines of the library that OST builds with (1.x and 2.x), and a library without the tuning still starts the call.
<!-- AC:END -->
