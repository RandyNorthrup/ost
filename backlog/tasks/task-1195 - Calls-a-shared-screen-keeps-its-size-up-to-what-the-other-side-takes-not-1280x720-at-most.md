---
id: TASK-1195
title: >-
  Calls: a shared screen keeps its size up to what the other side takes, not
  1280x720 at most
status: To Do
assignee:
  - '@calls'
created_date: '2026-12-26T05:26:00Z'
updated_date: '2026-12-31T01:55:00Z'
labels:
  - calls
  - parity
  - performance
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST sends a shared screen at 1280x720 at most: screencast.rs MAX_W/MAX_H (1280x720) fit every capture inside it, and webrtc_video.rs SCREEN describes a share as "up to 1280x720 at 10 fps". The limit dates from the first sharing commit (9a702f20a, 2026-11-06); no reason for it is written in the code or the spec.

What Teams does: TASK-0504's note of 2026-12-03 has one reading, Teams desktop to Teams desktop, the viewer's Call health showing the share at 1920x1080, AV1, 1.6-2.0 fps (one screen size). What a peer takes: our sdp_dictionary.bin and the meeting_media test carry max-fs=8160 for H.264 (1920x1088); what the peer really grants for the sharing line isn't checked.

Small text on a 1920x1080 or larger screen scaled to 1280x720 loses strokes; the viewer of a slide or code sees it blurred where Teams shows it sharp.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Read from Teams desktop first: the size and frame rate it sends for a 1920x1080 screen, for a larger one and for a single window, in a 1:1 call and in a meeting
- [ ] #2 OST sends a shared screen at its own size up to the peer's negotiated limits (max-fs, max-mbps, level) and steps down when the estimate or the encoder can't hold it; a test per limit
- [ ] #3 The encoder's time per frame at the new size, software and hardware, measured before and after on the slowest box; the call's audio doesn't suffer
- [ ] #4 Small text on a slide reads at least as well as in Teams' share of the same slide
- [ ] #5 A share of text or slides keeps to its target rate over 10 s (measured at 500 and 1500 kbit/s, 1280x720 and 1920x1080), and what a full-picture change costs is known and bounded
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26, the share overshoot (found by TASK-1176's share measurement on GitHub's runner, OpenH264 0.9.10, scene-change detection on and off identical): drawn slides of text and a 14 px scroll, 10 fps unless said, 10 s each.
- 1280x720 at 500 kbit/s: 1947 kbit/s (slide change) and 1533 (scroll); 1280x720 at 1500: 2327 and 1855; 1280x720 30 fps at 2500: 2380 and 1950; 1920x1080 at 1500: 4866 and 4842.
- A full-picture change costs one frame of 233-605 kB (36-70 kB for the scroll at 1280x720), with PSNR 27-32 dB before it: OpenH264's QP ceiling of 42 stops the rate control.
- The pictures were drawn test patterns, which can be much harder than real text: measure again with a captured slide and a code window first.
- First levers, one at a time: frame skipping on for shares (skip_frames is false today), the QP ceiling, and fewer frames per second for shares as Teams does (1.6-2 fps read on 12-03).
- Order (coordinator): right after the 1149 stack's first PR, before TASK-1010; a share at three times its target can also hurt the call's audio on a slow line.

2026-12-26, the levers measured on our own box (OpenH264 0.9.10, 10 s each; a captured letter, slide and code window at 1280x720 and 1920x1080, 500 and 1500 kbit/s; the baseline twice, spread 0): frame skipping, QP range 12-51, 5 and 2 fps, bitrate rate control, screen-content mode.
- No setting holds a page change of small text at 500 kbit/s: the first frame of a readable page is 99-209 kB (1.6-3.7 s on the wire at 500 kbit/s), against 62 kB for 1 s. Frame skipping did best (18 of 24 cases against 16 for today's settings) but leaves a 1920x1080 letter below 30 dB for 2.7 s.
- The QP ceiling isn't the cause, unlike the note above: in today's quality mode the highest QP used was 40, under OpenH264's 42, and a range of 12-51 changed nothing. (The crate's default QpRange(0, 51) is quietly turned into 12..42 by OpenH264; reported upstream as ralfbiedert/openh264-rs#101.)
- Today's settings stay. Next: a page change in two steps (a coarse first picture, then refinement), measured locally.
Proposed wording for #5 (coordinator; not applied, the criterion stays as written until it's agreed): A share of text or slides keeps to its target rate over 10 s (measured at 500 and 1500 kbit/s, 1280x720 and 1920x1080); after a full-picture change its small text is readable at least as soon as in Teams' share at the same limits, from the page change until the text is readable.

2026-12-26 (calls, main 93f01e6ae), a page change in two steps (a coarse first picture, then sharper ones): measured on our own box, and dropped.
Set-up: a local measurement harness (never pushed). OpenH264 0.9.10 with today's settings, the captured letter, slide and code window, 10 fps, the page change after 5 s. The link is a queue at exactly the target rate, with nothing paced or dropped. Times run from the page change until the frame arrives. Readable means within 1 dB of today's settled PSNR: at full size for the smallest text, at half size for headings. Variants: today; two steps from 1/4, from 1/4 then 1/2, and from 1/8 then 1/4 then 1/2; frame skipping alone and with steps; 720p first, then full size.
| case | today: first picture / text readable | best two-step: first / readable | frame skipping: first / readable |
|---|---|---|---|
| letter 720p 500 | 3.9 s / 7.3 s | 2.4 s / 8.4 s | 2.1 s / never (settles 34.8 dB, today 38.4) |
| letter 1080p 500 | 7.6 s / 7.6 s | 5.2-5.6 s / never (stays at 18 dB) | 2.9 s / 4.3 s |
| letter 720p 1500 | 1.2 s / 1.2 s | 0.45 s / 1.9 s | 1.2 s / 1.2 s |
| letter 1080p 1500 | 1.6 s / 3.3 s | 0.7 s / 2.5 s | 1.2 s / 2.2 s (22% fewer bytes) |
| slide, any | 0.2-0.6 s / 0.2-0.7 s | 0.1-0.5 s / 0.5-4.6 s | as today |
| code, any | 0.5-1.3 s / 0.5-3.1 s | 0.2-0.5 s / 0.9-4.1 s | 0.5-1.1 s / 0.5-1.7 s, but 2-5 dB lower at 500 (720p 39.2 dB, today 44.4) |
Why two-step is out:
- A step is sent only once the link has sent everything before it, so it never overtakes the old page's queue. Today's stream already sends more than its target before the change (letter at 500 kbit/s: 1.57x at 720p, 2.05x at 1080p, even at rest). The link is never idle, so the next step never comes, and at 1080p/500 the page stays at the coarse first picture (18 dB) for good.
- Where it does refine (1500, or easy pages), the sharper steps cost about as much as the full page at once, so the small text is readable later than today in most cases, with 10-45% more bytes.
- 720p first then full size costs a second full-size keyframe and is worse everywhere.
Don't build it again. Frame skipping for shares is the candidate to judge against Teams' own times on the same pages and rates (Sunday's window). Before that: today's overshoot at rest, measured on its own, with the rate we announce to the pacing checked against what the encoder makes; and for frame skipping, a cap on frames skipped in a row and the loss on code after 5 s of standstill.

#1, the 1:1 half, read by callbar in slot w1229 (2026-12-29 03:39-03:57 UTC): Teams 26334 on both sides, Test 5 sharing from testpc2, Test 1 watching on winpc (screen 1920x1080), numbers from Call health > Screen Sharing at 10 s and 30 s after the share started. The content is a Notepad text; "scroll" is one line every 100 ms. Codec av1 in software everywhere, loss 0 %.

| what is shared | size sent | still, 10 s / 30 s | scrolling, 10 s / 30 s |
| a 1920x1080 screen | 1920x1080 | 0.1 Mbps, 3.9 fps / about 0, 1.9 fps | 0.14 Mbps, 3.7 fps / 0.16 Mbps, 3.7 fps |
| a 2560x1440 screen | 2560x1440 | 0.15 Mbps, 1.9 fps / about 0, 1.9 fps | 0.17 Mbps, 3.4 fps / 0.3 Mbps, 3.8 fps |
| a 3840x2160 screen | 2560x1440 at 10 s, 3840x2160 at 30 s | 0.01 Mbps, 2.8 fps / about 0, 1.9 fps | not read |
| one window, 1200x800 | 1190x794 | 0.08 Mbps (sender), 4.2 fps / 0.02 Mbps, 3.8 fps | not read |

So Teams sends a screen or window at its own size, up to 3840x2160 (there it starts smaller), and with text it stays under 4 frames a second. The viewer's fps are the frames Teams counted, not a limit it was asked for; a video or fast motion wasn't shared.
Open for #1: the same three rows in a meeting (S4-S6). They were not run: the meeting was never joined. Second try booked for 2026-12-31 22:00 UTC (slot w1231s).
<!-- SECTION:NOTES:END -->
