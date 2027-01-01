---
id: TASK-1476
title: >-
  On a loudspeaker, what you say in a call's first second can be lost while the
  other person speaks
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2027-01-01T06:57:00Z'
labels:
  - calls
  - audio
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When both people speak as a call begins and one of them listens on a loudspeaker, that person's first words can be missing for the other. TASK-1475 cures it for headphones, where no echo comes back. A loudspeaker needs another way.

Measured with the echo canceller alone, as OST sets it up (webrtc-audio-processing 1.3, 12 pairs of made-up voices, both speaking, an echo of nothing to all of the played voice, 60 and 150 ms late): 7 to 8 of 12 lose the first second, which means less than 0.3 of the level it has when the other one is silent. The median share that goes out is 0.21 to 0.26.

The cause is the canceller's first assumption, that all of the far side's sound comes back. With the library's lower one (a tenth) only 0 to 1 of 12 lose the first second (median share 0.67 to 0.87), but the other side hears more of themselves. Echo alone, as loud as the voice, all processing on, about 1650 to 2050 put in, what is left (median of the 12):

| Echo comes | 1st second: today, lowered | 2nd second: today, lowered | 3rd second: today, lowered |
| --- | --- | --- | --- |
| 100 ms late | 1, 273 | 285, 285 | 1, 1 |
| 150 ms late | 0, 307 | 38, 200 | 0, 0 |
| 200 ms late | 3, 294 | 52, 384 | 2, 3 |

So lowering it for everybody isn't the answer. The way is open. Two ideas, neither tried: start from what the canceller learnt about this loudspeaker in the last call; and use the library's own echo statistics (echo return loss), which might also show that loudspeakers are plugged into a headphone jack, so that the next call starts carefully there.

Not known: how Teams' own sound engine behaves here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The trade: over the 12 pairs of voices fewer first seconds are lost on a loudspeaker than today (7 to 8 of 12), and from the second second on no more echo is left than today, with an echo as loud as the voice and 100, 150 and 200 ms late and with one of a tenth, half and one and a half times it 40 ms late.
- [ ] #2 What is left of the echo in the first second is measured for the same cases and written down beside today's.
- [ ] #3 The same in the real program, two OSTs against the mock services with the speaker's sound fed back into the microphone: lost seconds and echo, before and after.
- [ ] #4 A test in OST's own suite holds #1 and is red when the change is taken out.
- [ ] #5 It works with both lines of the library that OST builds with (1.x and 2.x).
<!-- AC:END -->
