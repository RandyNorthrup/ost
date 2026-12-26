---
id: TASK-1158
title: A consult call starts with the mic open when the held call has Don't use audio
status: To Do
assignee: []
created_date: '2026-12-25T14:54:00Z'
updated_date: '2026-12-26T03:11:00Z'
labels:
  - calling
  - audio
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found going through every reader of a call's mute for Codex's P1 on #981 (TASK-1146 follow-up). A consult call (Consult then transfer) starts with the window's own mute (backend_calling.rs consult_call: begin_mute(WINDOW_MUTED)); "Don't use audio" chosen on the call it holds isn't carried, so the consult call's mic is open unless you muted. The same in 0.6.6. It isn't a takeover (the first call stays, held), so mic_shut isn't used there; what Teams does with the consult call's audio then is not measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams desktop does with a consult call's microphone when the call it holds has Don't use audio is measured live and noted
- [ ] #2 OST's consult call starts as Teams' does in that case
- [ ] #3 A unit test and a red drill by name
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
cb1226s leg A (2026-12-26 02:39–02:41 UTC; test5 on testpc2 calls test1 on testpc1, audio, Teams 26334; call windows 1073 x 673 and 1008 x 712): Teams offers no "Don't use audio" in a work 1:1 call at this width: not on the incoming toast (its buttons: More options, Dismiss notification, Accept with audio, Decline call; More options not opened), not in any menu button of the call bar (View, Open video options, Open audio options, the header's Settings and more), not in More or its submenus, not in Audio settings. The bar itself has Transfer, Consult, Dial pad and Hold (left of Chat), so a consult starts from the bar. testpc2's mic is disabled because the PC has no microphone (Device settings: "No microphone was found"), not by a Don't use audio choice. #1 stays open: a consult call from a held call has not been read yet. Evidence: ~/.cache/ost-agents/callbar/cb1226s/slot/out/A-toast.json, A-bar-*.json, A-popups-*.json, A-menus-*.json, A-transfer-*.json, A-dev.json.
<!-- SECTION:NOTES:END -->
