---
id: TASK-0504
title: >-
  After a hold moves a 1:1 call to the music mixer, a shared screen doesn't
  reach the other side
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T12:59:00Z'
updated_date: '2026-12-04T06:14:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0480 (2026-12-03). A hold in a 1:1 call moves both sides' media to Teams' music mixer (newOffer, fromMixer, application/sdp-ngc-0.5), and after the resume the call stays there (its answers keep coming fromMixer). Sharing then works for the sharer (re-offers in 0.5 are answered, the call stays up, since TASK-0480), but the other side shows nothing: OST Test 2 in OST (testpc1) and OST Test 2 in Teams desktop (testpc2) saw no shared screen from OST Test 3 after a hold and resume. OST answers the mixer's offer as a plain call (not as a meeting: MidMap::for_meeting_offer) and turns down its x-data line, so the processor gets no media control plane (source ids, subscriptions) from us. Evidence: docs/qa/remote-control/b-hold-then-share.txt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a hold and resume in a 1:1 call, OST's shared screen shows in Teams desktop and in OST on the other side
- [x] #2 After a hold and resume, the other side's shared screen shows in OST
- [x] #3 What Teams desktop does after a hold (stays on the mixer or moves back) is measured and matched
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams desktop to Teams desktop: hold, resume, share; check the viewer gets the share (Call health) and where media runs (pktmon).
2. If Teams works: answer the mixer's new offer in a 1:1 call as a meeting processor's (data channel, MCP), and ask for the other side's share there.
3. Check live both directions after a hold.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-03 Teams desktop to Teams desktop (testpc1 ost-test1 -> testpc2 OST Test 2, Windows 11): hold, resume, then share: the viewer's Call health shows the share received (1.6-2.0 fps, 1920x1080, av1) and offers Take control. pktmon: a fresh call runs peer to peer on the LAN (audio/video and the data line on separate port pairs); after hold and resume everything goes to 52.115.70.253:3480/3481 (the mixer) and stays there. So it is not a Teams limitation: only OST's path fails. Evidence: docs/qa/remote-control/b-hold-teams-to-teams.txt.
- Fix: a 1:1 call's new offer fromMixer is answered as a meeting processor's (MidMap::for_meeting_offer), so the data channel and media control plane run with the mixer; the other side's share is asked for there (show_share outside meetings too).

- b9 live (18:55-19:02 UTC): after Teams' Hold and Resume the mixer's newOffer (fromMixer, ngc-0.5: audio, camera, 9 slots, sharing, data) is answered as a meeting (MCP session up on the mixer); Teams then shared its window and OST asked for it by its roster source (MCP source request 425 -> ok), decoded its frames (1186x752) and give / take control ran on the mixer's data channel (request, Give control, call end mid-control). The 1:1 roster handler now asks for the share and watches it when the roster carries streams.
- Still open (AC1): OST's own share after a hold doesn't reach Teams (Call health receives nothing). The mixer's acknowledgement of the move carries updateMediaDescriptions and controlVideoStreaming links; OST's placed 1:1 call doesn't take them (OutgoingCall::retarget isn't reached for it, and it only replaces a media descriptions link it already has), so the share is re-offered instead of described. Next step: take the moved leg's links for a 1:1 call and describe the share as in an invited meeting.

- Codex review fix (not re-run live): a 1:1 call on the mixer also asks for the other person's camera by its roster video source and shows it from the receive slot (Backend callRemoteFrame; empty means the peer-to-peer "remote" frame).

- Cause of AC1 (2026-12-04): the mixer's acknowledgement of the move (call/mediaAcknowledgement) names updateMediaDescriptions with callLeg null, so leg_retarget never took it and OST kept re-offering its share, which the mixer answers but never forwards. Fix: outgoing::processor_media_descriptions takes the link; placed and answered calls adopt it (adopt_media_descriptions) and from then on describe camera and share as in a meeting; a description refused while the move is still under way (406, 491 Escalation in progress) is retried.
- Live (hold-control-live.txt): run C, OST to Teams 26304 on testpc2, hold and resume, then share: described (200), Teams shows the share and offers Take control, control on the mixer works. Run D, OST to OST: the other side's camera after a hold shows from its receive slot; a new call after it shows it on remote again.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's own share after a hold now reaches the other side, and both sides' camera and share work on Teams' mixer.

- Teams to Teams (measured): a hold moves a 1:1 call to Teams' mixer for good, and sharing still works there.
- OST answers the mixer's move as a meeting processor's (data channel, media control plane), asks for the other side's share and camera by their roster sources, and shows the camera from its receive slot.
- OST takes the mixer's updateMediaDescriptions link (from its acknowledgement, whose callLeg is null) for placed and answered calls and describes its camera and share to the mixer as in a meeting; a description refused while the move is under way is retried.
- Live: Teams' share and control after a hold (testpc2), OST's share after a hold reaching Teams with control (testpc2), the other side's camera after a hold (OST to OST). Evidence: docs/qa/remote-control/hold-control-live.txt.
- New problems with Teams 26334: TASK-0523, TASK-0524.
<!-- SECTION:FINAL_SUMMARY:END -->
