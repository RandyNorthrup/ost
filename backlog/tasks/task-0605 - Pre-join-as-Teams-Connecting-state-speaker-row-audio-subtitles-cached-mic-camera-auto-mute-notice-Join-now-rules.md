---
id: TASK-0605
title: >-
  Pre-join as Teams: Connecting state, speaker row, audio subtitles, cached
  mic/camera, auto-mute notice, Join now rules
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-09T02:57:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §2, L363-L440, table at L766-L772, L863-L866, L896): after Join now the pre-join stays up in the Connecting state (title "Connecting" with animated dots, everything disabled, focus on Cancel; Cancel calls tryStopCall / abandonCallingIntent) until the call connects or the lobby holds it. Computer audio's speaker row has a speaker on/off switch ("Turn speaker off/on ({{shortcut}})") and a volume slider (enablePrejoinComputerAudioVolumeSlider) beside the speaker flyout. Audio options show the wide subtitles ("Use your default mic and speaker.", "Use the meeting room's audio system.", "We'll mute your device when you join.") when nothing is selected or on the suggested option, narrow forms below 720 px, and Don't use audio's body "Join muted to avoid causing audio disruption.". Mic and camera state are cached between pre-joins (L418). "There are already {{n}} people in the meeting. We have muted your mic." (threshold preJoinAutoMuteParticipantThreshold, likely 4). Join now is enabled only when the state allows, an audio option is chosen, you're online and the name is valid (L408).
Gap items: docs/parity/gaps-calls-meetings.md §14 (7 items: Connecting state, Computer audio content, audio subtitles, cached choices, auto-mute notice, Join now enabled).
Built so far: desktop/qml/PreJoin.qml (lobby state L110-L113, mic switch and device flyouts L905-L960, AudioFlyout.qml, Test mic and speaker, Phone/Room subtitles L1017/L1052, prejoinAudio cache L309/L326, canJoin L312); TASK-0049, TASK-0219, TASK-0356.

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After Join now the pre-join stays open showing "Connecting" with animated dots, all controls disabled and focus on Cancel; Cancel abandons the join; it closes when the call connects, as Teams desktop does, checked side by side
- [ ] #2 Computer audio's speaker row has the speaker on/off switch and the volume slider, and joining with the speaker off joins with the speaker off
- [ ] #3 Audio options show Teams' wide and narrow subtitles under Teams' rules, and Don't use audio shows "Join muted to avoid causing audio disruption." when selected
- [ ] #4 Mic and camera on/off are remembered between pre-joins as Teams remembers them
- [ ] #5 Joining a meeting that already has Teams' threshold of people shows the auto-mute notice and joins muted
- [ ] #6 Join now is disabled offline and while the state forbids it, matching Teams
- [ ] #7 Unit tests for the state rules; live comparison with Teams desktop on testpc1/testpc2
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: "More video settings" in the pre-join camera flyout (PreJoin.qml:1533-1590); the selected-option text "Join muted to avoid causing audio disruption." (PreJoin.qml:1103)
<!-- AC:END -->
