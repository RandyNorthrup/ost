---
id: TASK-1185
title: >-
  Call window: a 1:1 call's More has Record and transcribe, Language and speech
  and Settings ▸ Call health as Teams 26334
status: To Do
assignee: []
created_date: '2026-12-26T03:08:00Z'
labels:
  - calls
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334, a 1:1 audio call between two work accounts (cb1226s leg A, 2026-12-26 02:40 UTC, testpc2 as OST Test 5 and testpc1 as OST Test 1, call window 1073 x 673 on testpc2): More lists the person, Record and transcribe ▸ (Start recording, Start transcription), Video effects and settings, Audio settings, Language and speech ▸ (Show live captions Alt+Shift+C, Turn on RTT for this call), Settings ▸ (Call health), and Park Call for the account with Teams Phone. OST's bar rules (src/calling/ubar.rs) leave Record and transcribe and Language and speech to meetings and group calls (and personal 1:1 calls), and Settings ▸ to meetings, group calls and the centred layout, so a work 1:1 call has none of them. Evidence: A-menus-testpc1.json, A-menus-testpc2.json in ~/.cache/ost-agents/callbar/cb1226s/slot/out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's More in a work 1:1 call has Teams 26334's rows and submenus in Teams' order: Record and transcribe ▸, Video effects and settings, Audio settings, Language and speech ▸, Settings ▸ Call health, and Park Call where Teams shows it
- [ ] #2 Each row does what Teams' does in a 1:1 call (recording and transcription, live captions, RTT, Call health), or is shown as Teams shows it when OST can't (named in the notes)
- [ ] #3 A unit test for the 1:1 rules and a red drill by name
<!-- AC:END -->
