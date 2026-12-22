---
id: TASK-0985
title: >-
  Calls: 1:1 camera on a weak uplink keeps pacing 600 kbit/s; Teams desktop asks
  for a keyframe every 5 s
status: To Do
assignee: []
created_date: '2026-12-22T11:23:00Z'
labels:
  - calls
  - video
  - network
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In slot cb860 (2026-12-22, testpc1 OST -> Teams desktop 26334 on testpc2, 640x360 camera), OST's uplink was held to 1000 kbit/s and then to 500 kbit/s with tbf (burst 6000, latency 200 ms).

- main (38f7350fc; src/calling same as today's main), leg C1:
  - It paced at 600 kbit/s in every phase.
  - It sent 640x360 at 15 fps.
  - Teams desktop asked for a keyframe 1 time at 1000 kbit/s and 26 times at 500 kbit/s (about every 5 s, so its picture kept breaking).
  - The audio receiver reports went from 0 to 8 lost.
- #860 (f8a2783f3, abs-send-time + REMB), leg C2:
  - The send-side estimate (from Teams desktop's REMB, no TWCC answered) fell from about 3100 kbit/s (open) to 1500-2500 (1000 cap).
  - It then stayed at exactly 2087 kbit/s through the 500 cap.
  - The pace stayed at 600, and there were 25 keyframe requests at 500 kbit/s. Same outcome as main.
- The #652 stack (#652 to #659) doesn't change this.
  - Its estimate only exists with transport-wide-cc. Teams desktop's 1:1 answer has none, so the camera runs at the size table (575 kbit/s for 640x360).
  - EstimateCap only follows an estimate once it has been above that rate.
  - Nothing lowers the camera rate from receiver-report loss or keyframe requests.

So on a weak uplink a 1:1 camera call with Teams desktop is bad today, with or without #860. Teams' own sender at 500 kbit/s is measured in the repeat slot (C3); compare with it.

Side note from leg R3 (OST #860 -> Teams web): Teams web sent OST only 320x180 at about 120 kbit/s although OST's REMB said 1110 kbit/s. OST sends no p2p-video-sub on that build (TASK-0949 isn't in it), and with TASK-0949 Teams desktop went to 640x360 at 30 fps. So it's most likely what we don't ask for, not Teams web's own limit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a 1:1 with Teams desktop and the uplink held to 500 kbit/s, OST's camera rate goes under the cap within a few seconds, and Teams desktop's keyframe requests drop to none or about as few as at 1000 kbit/s; measured live, numbers in the task
- [ ] #2 The signal used (REMB, receiver-report loss, keyframe requests or the delay of our own packets) has a unit test that fails without the change
- [ ] #3 No change at 1000 kbit/s or with an open link (same size, rate and keyframe requests as main); measured live
<!-- AC:END -->
