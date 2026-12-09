---
id: TASK-0602
title: >-
  Mic and Camera buttons as Teams: all disabled reasons, pending/error states,
  announcements, mic level in the icon, speaker toggle
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-09T02:57:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §3): Camera tooltips "Turn camera off" / "Turn camera on", "Turning on camera…" while toggling, icons call-video / -off / -disabled / -error, aria "Disabled due to internal failure"; 13 ordered Camera disabled reasons (e.g. "No available camera found", "You can share your video when you're done screensharing") and 13 ordered Mic reasons (hard mute "Only meeting organizers and presenters can unmute" / "Only select participants can unmute" / "Unavailable until the meeting starts", "Audio devices loading...", "No audio devices available", "Unable to unmute yourself.", policy, "Unmuting..."/"Muting...", permission, "Your microphone isn't working…"); Mic tooltip variant "Mute mic (speaker is muted)", announcements "Your microphone is muted" / "Your microphone is unmuted", minToggleMutePeriod 100 ms, live volume meter in the mic icon (enableMicVolumeIndicatorInUbarMicIcon); hard-mute hints "Mic is disabled for all attendees." / "Raise your hand if you'd like to speak."; speaker toggle Ctrl+Shift+U (§13).
Gap items: docs/parity/gaps-calls-meetings.md §5 (7 items: mic meter, mic label/tooltip, ordered disabled reasons, hard-mute hints, camera toggle states, speaker toggle).
Built so far: TASK-0048 (Camera ▾/Mic ▾, first reasons), CallWindow.qml cCamera/cMic (~6278-6316), micRestricted/videoRestricted (CallWindow.qml:546-547), TASK-0060 muted alert, speaker mute button in AudioFlyout.qml:110.

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Camera and Mic show every one of Teams' disabled reasons in Teams' order when their condition holds (unit-tested reason ordering)
- [ ] #2 Camera shows "Turning on camera…" while toggling and Teams' disabled/error icons
- [ ] #3 Mic toggles announce Teams' strings, debounce 100 ms, and show "Mute mic (speaker is muted)" when the speaker is muted
- [ ] #4 The mic icon shows a live level meter as Teams does
- [ ] #5 Hard-muted attendees see Teams' hints
- [ ] #6 Ctrl+Shift+U toggles the speaker
- [ ] #7 Checked side by side with Teams desktop on winpc
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the in-call speaker volume starts at 100, not Teams' 50, isn't saved as speakerVolume, and unmuting jumps back to 100 (src/calling/audio.rs:32, AudioFlyout.qml:108)
<!-- AC:END -->
