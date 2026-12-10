---
id: TASK-0626
title: >-
  Content sharing as Teams: viewer zoom and pan, 1:1 presenting label, Share
  disabled reasons, sharer border
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-10T02:39:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §9 L820-L827, §10 L881, §13 L968; calls.md §19; meetings.md §15): viewers can zoom and pan shared content (+/− buttons, Ctrl+scroll, Alt+Shift + / − / 0 / arrows). Share disabled reasons as tooltips: "Only meeting organizers and presenters can share", server-muted, audio-only, policy. The 1:1 viewing layout puts content in Central with the other person to the side (spec §8.2 L764); verify whether Teams shows any "<peer> is presenting" label. Teams draws a red border around the shared screen (native; verify).
Gap items: docs/parity/gaps-calls-meetings.md §12 (4 items: viewer zoom, viewer label, Share disabled reasons, red border).
Built so far: Pop out of shared content (desktop/qml/CallWindow.qml:1515, 4210), meeting content name tag (CallWindow.qml:3601), 1:1 chip (CallWindow.qml:3701), Share tooltip and Stop sharing (CallWindow.qml:6336); TASK-0047, TASK-0210.

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A viewer can zoom and pan shared content with Teams' buttons, Ctrl+scroll and Alt+Shift shortcuts, checked side by side with Teams desktop
- [ ] #2 A disabled Share shows Teams' reason tooltip for attendees, server mute, audio-only and policy
- [ ] #3 The 1:1 viewing layout and label match Teams desktop (chip kept or removed per the live check)
- [ ] #4 Sharing a screen shows Teams' border around the shared screen if Teams draws one (recorded either way)
- [ ] #5 The share tray's Browse my computer opens a local file picker and shares the picked file as Teams does
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR #355 (1:1 share from Teams on the web): Teams web's first 1:1 offer has audio, video, sharing and data lines, which OST took for a media processor's meeting offer (MidMap::for_meeting_offer) and answered as a meeting, so its sharing line sat under mid 11 while the call used mid 2 and Share said "This call can't take a shared screen". A processor names each line's stream (a=x-source-streamid) and a peer doesn't; that is now required. share_blocker() logs why a call can't share.
- Live (linuxlt, 2026-12-09 14:00 UTC, Teams web test2 → OST test3, 1:1 video call): receiving Teams web's shared tab works (OST shows "OST Test 2 is presenting"); sending reaches the desktop portal (the end-to-end send needs a picker click on linuxlt, not done by rule; the send path is TASK-0523's 1:1 code).

- PR #327 (Share disabled reasons): src/calling/share_gate.rs is Teams 26304's ShareButton rules (unified-bar-container-manager `dk`/`mk`): disabled for a VDI E2EE call, the bar's forced disable (hold, lobby), our sharing server-muted (only with disableShareButtonIfServerMuted, off in production), audio-only (watermark / preventScreenCapture the client can't enforce), not connected, an attendee not sharing, a chat share with ScreenSharingMode Disabled and nothing else allowed, a popped-out BYOD room, the other org blocking content; tooltip ladder: "Sharing is not available for VDI E2EE calls/meetings.", "You don't have permission to share content in this meeting.", "Only meeting organizers and presenters can share", "Screensharing is unavailable for audio-only participants", the external-tenant text, "Your admin has disabled sharing.", then "Stop sharing" / "Share content (Ctrl+Shift+E)". The compact view takes the same rules.
- Side by side: Teams desktop 26334 (testpc2) shows "Share content (Ctrl+Shift+E)" as OST does; Teams web (attendee) shows "Only meeting organizers and presenters can share" wrapped at 240, as OST now does. The policy input (ScreenSharingMode etc.) comes with TASK-0642's meeting policy read.
<!-- SECTION:NOTES:END -->
