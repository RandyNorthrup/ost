---
id: TASK-1157
title: >-
  The lobby's mic switch shows on while recording consent keeps the waiting call
  muted
status: To Do
assignee: []
created_date: '2026-12-25T14:49:00Z'
labels:
  - calling
  - audio
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex P2 on #981 (TASK-1146 follow-up). In a meeting lobby where recording consent is already required, turning the lobby's mic switch on calls mute_to(false), which only emits recording_consent_asked and returns; nothing in the pre-join window listens (RecordingConsent.qml lives in the call window, not created in the lobby). lobby_mic still answers true, so the switch shows on and the window keeps it as the join's mic, while the call stays muted, through admission too. Nobody is heard: the mic stays shut; only the switch shows the wrong state, and the call window shows the call muted once admitted.

It needs the consent details on the call while it waits in the lobby: they come only through call events (backend.rs, recordingConsentDetails / meetingCapability on slot.outgoing, not gated on the lobby); the lobby's join answer carries none. Whether Teams sends them to a participant in the lobby is not measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Whether Teams sends a meeting's recording consent details to a participant waiting in its lobby is measured live and noted
- [ ] #2 When consent is required while waiting in the lobby, the lobby's mic switch never shows on while the call stays muted: it stays off, or the wish is kept and consent is asked once admitted
- [ ] #3 A unit test and a red drill by name
<!-- AC:END -->
