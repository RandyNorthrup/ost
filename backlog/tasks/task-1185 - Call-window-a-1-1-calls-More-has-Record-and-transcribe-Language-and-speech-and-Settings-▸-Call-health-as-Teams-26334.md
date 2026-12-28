---
id: TASK-1185
title: >-
  Call window: a 1:1 call's More has Record and transcribe, Language and speech
  and Settings ▸ Call health as Teams 26334
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T03:08:00Z'
updated_date: '2026-12-26T23:43:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Settings ▸ with Call health in a work 1:1 call (#1026).
2. Record and transcribe ▸ and Language and speech ▸ in a work 1:1: shown once their own captures (the 13:05 UTC slot of 2026-12-26) say how they work there, or shown as Teams shows them, named in the notes.
3. The unit test and red drill for the 1:1 rule set as a whole.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Also on Teams 26334's 1:1 call window (cb1226s leg A, 2026-12-26 02:40 UTC), not compared with OST yet:
- Copilot: ai-control-ubar-indicator at the top, on testpc1 (OST Test 1) only; its menu has one checkbox item, "Copilot". OST: MeetingCollabButton shows in a 1:1 call only with copilot_calls (src/calling/ubar.rs).
- Encryption: e2ee-status at the top left, a button that opens a dialog; the dialog wasn't opened. OST: E2EEncryptionIndicator.
- No microphone: callingAlertDismissButton_NoAvailableMic, an alert with a dismiss button on testpc2, which has no microphone (Device settings: "No microphone was found"); its text wasn't read. OST: NoMicAlert.qml.

First check (2026-12-26, OST main 5253c0934 and the Teams 26334 bundle): OST already has Video effects and settings, Audio settings, Park Call and Call health in a work 1:1 call; Call health is a row of More there, where Teams has it under Settings ▸ (OST shows SettingsMenuControl in meetings, group calls and centered only). Record and transcribe ▸ and Language and speech ▸ (live captions, RTT) are hidden in a work 1:1 call and can't work there yet: each is its own task (one for record and transcribe, one for live captions and RTT), each starting with a capture of Teams. This task keeps More's order, Settings ▸ Call health, and showing those two rows as Teams shows them until they work.

On main (#1026, merged 2026-12-26 08:27 UTC): Settings ▸ shows in a work 1:1 call (src/calling/ubar.rs), with Call health as its only row, as Teams 26334 (cb1226s leg A). Before, a 1:1 call's More had no Call health at all (a hidden Settings ▸ takes its rows with it). A 1:1 with a phone number, a test call, voicemail and a personal account's 1:1 (`centered` is the user's new-controls setting, not the account's kind) weren't read and stay as they were, with no Settings ▸ and no Call health in More. Test a_work_one_to_one_more_has_settings_with_call_health checks the work 1:1 and that the phone and personal 1:1 are unchanged: all 33 ubar tests green on bd2c1a93d (ghbuild run 51913301635); red drills: the 1:1 rule removed fails at "Settings ▸ in a work 1:1 call's More" (run 51906657555), only the personal exclusion removed fails at "a personal 1:1 keeps its More as it was" (run 51913302486). Nothing ticked: #1 still needs Record and transcribe ▸ and Language and speech ▸ in a work 1:1 (their captures start in the 2026-12-26 13:05 UTC slot), #2 their behaviour or Teams' way of showing them, #3 the unit test and drill for the whole 1:1 rule set.

State check 2026-12-26 (main 574489ec3): #1026 is on main (Settings ▸ with Call health in a work 1:1's More). Nothing is ticked, and Done still needs all three criteria: #1 Record and transcribe ▸ and Language and speech ▸ shown in a work 1:1's More in Teams' order (Teams' captures of both are in the cb1226v slot, 2026-12-26 13:05 UTC; each is then built in its own task, or shown as Teams shows it and named here); #2 those rows doing what Teams' do, or shown as Teams shows them where OST can't; #3 the unit test and red drill for the whole 1:1 rule set, once the rows are in.

State check 2026-12-26 (main 169e81628): still open as in the check above. One correction: since 69fa43c13 a 1:1 with a phone number has More, Settings, Call health too, so the note that phone calls stay as they were no longer holds.
<!-- SECTION:NOTES:END -->
