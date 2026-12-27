---
id: TASK-1211
title: A stalled sound server holds the main thread through Qt's audio device list
status: To Do
assignee: []
created_date: '2026-12-26T12:26:00Z'
labels:
  - audio
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With PipeWire stopped, a ring held OST's main thread about 2.5 s (linuxlt 2026-12-26, t=105 in both the s and sp rounds: chooseMs through outputLive and other QMediaDevices::audioOutputs() callers). Every caller of Qt's audioDevices() waits on its call_once while the backend waits for the server.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A ring and a device list holds the main thread for at most 200 ms with the sound server stopped, measured on linuxlt
- [ ] #2 The callers that reach Qt's device list on the main thread are listed in the notes, each with its measured wait
<!-- AC:END -->
