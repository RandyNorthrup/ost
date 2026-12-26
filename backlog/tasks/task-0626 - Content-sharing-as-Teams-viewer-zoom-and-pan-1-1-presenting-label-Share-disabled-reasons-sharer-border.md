---
id: TASK-0626
title: >-
  Content sharing as Teams: viewer zoom and pan, 1:1 presenting label, Share
  disabled reasons, sharer border
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-25T22:28:00Z'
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
- [x] #3 The 1:1 viewing layout and label match Teams desktop (chip kept or removed per the live check)
- [ ] #4 Sharing a screen shows Teams' border around the shared screen if Teams draws one (recorded either way)
- [ ] #5 The share tray's Browse my computer opens a local file picker and shares the picked file as Teams does
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR #355 (1:1 share from Teams on the web): Teams web's first 1:1 offer has audio, video, sharing and data lines, which OST took for a media processor's meeting offer (MidMap::for_meeting_offer) and answered as a meeting, so its sharing line sat under mid 11 while the call used mid 2 and Share said "This call can't take a shared screen". A processor names each line's stream (a=x-source-streamid) and a peer doesn't; that is now required. share_blocker() logs why a call can't share.
- Live (linuxlt, 2026-12-09 14:00 UTC, Teams web test2 → OST test3, 1:1 video call): receiving Teams web's shared tab works (OST shows "OST Test 2 is presenting"); sending reaches the desktop portal (the end-to-end send needs a picker click on linuxlt, not done by rule; the send path is TASK-0523's 1:1 code).

- PR #327 (Share disabled reasons): src/calling/share_gate.rs is Teams 26304's ShareButton rules (unified-bar-container-manager `dk`/`mk`): disabled for a VDI E2EE call, the bar's forced disable (hold, lobby), our sharing server-muted (only with disableShareButtonIfServerMuted, off in production), audio-only (watermark / preventScreenCapture the client can't enforce), not connected, an attendee not sharing, a chat share with ScreenSharingMode Disabled and nothing else allowed, a popped-out BYOD room, the other org blocking content; tooltip ladder: "Sharing is not available for VDI E2EE calls/meetings.", "You don't have permission to share content in this meeting.", "Only meeting organizers and presenters can share", "Screensharing is unavailable for audio-only participants", the external-tenant text, "Your admin has disabled sharing.", then "Stop sharing" / "Share content (Ctrl+Shift+E)". The compact view takes the same rules.
- Side by side: Teams desktop 26334 (testpc2) shows "Share content (Ctrl+Shift+E)" as OST does; Teams web (attendee) shows "Only meeting organizers and presenters can share" wrapped at 240, as OST now does. The policy input (ScreenSharingMode etc.) comes with a later task's meeting policy read.

- PR #344 (viewer zoom and the presenter's name tag): Teams' ZoomUIControls (enableScreenSharingZoomUIControl, on outside VDI): steps 100/120/145/170/200 %, Ctrl+wheel at the pointer, drag to pan, Alt+Shift +/=, -/_, 0 and the arrows (20 px), Zoom out / Zoom in / Reset zoom (22 x 22, 16 px Subtract/Add, 20 px PageFit; #BDBDBD disabled, the filled glyph in the brand colour on hover) after the presenter's name in a 12 px name tag; announcements "Zoomed in to {n}%", "Zoomed out to {n}%", "Zoom is reset to 100%". Teams has no "{name} is presenting" string: the 1:1 chip is replaced by the same name tag with zoom (AC #3).
- Live: measured Teams web (OST Test 2 viewing OST's test pattern) for geometry, colours and the transform arithmetic; OST as viewer of Teams desktop 26334's shared Paint test window (testpc2 → testpc1 WSL): 120 % → 145 % at the pointer, reset to 100 % with − disabled and Reset hidden.
- Sharer border (AC #4): Teams draws none in JS; whether Teams desktop draws a native border is still to record.

- AC #4 (sharer border): Teams desktop 26334 draws one, from its native ScreenBorderWindow (2 px yellow #F1D832 / #FFE640 over the shared window's visible frame, kept out of the capture). OST: ShareBorder.qml around a shared screen (the portal's monitor), excluded from capture where KWin can; a window share has none (its place is unknown on Linux).

- AC #4 status: screen shares done; window shares not yet. KDE's portal returns no window id for a window stream (only source_type; KWin names the PipeWire stream kwin-screencast-<desktopFileName>); its restore data (persist_mode ≠ 0) carries the window's appId and title, which a KWin script could map to the window's frameGeometry and follow. Unchecked until that is built and checked live.

- Window shares (#381, stacked on #379): the window comes from the portal's restore data (persist the share, read the permission store's "screencast" entry, delete it at once; KDE's payload names appId + title), matched to a KWin window by a script (shared_window::choose_window: none rather than a wrong one) and followed by another (frameGeometry, minimized, current desktop). Unit tests: kdes_restore_data_names_the_shared_window, the_shared_window_is_named_only_when_it_is_certain. Live check waits for a human pick on linuxlt.
<!-- SECTION:NOTES:END -->
