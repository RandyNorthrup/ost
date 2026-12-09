---
id: TASK-0631
title: >-
  Calling lines as Teams: delegate calls, multi-line and private line, caller
  ID, call queues, busy options, several held calls and Lock Call
status: To Do
assignee: []
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-09T05:39:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams Phone features (docs/parity/calls.md §3, §12-16, §24-25): Calls app line tabs (Personal plus delegator tabs with Ongoing/Join, number tabs for multi-line users), Call as myself / on behalf of a delegator, shared line appearance, caller ID choice, private line, Settings › Calls › Call queues (agent opt-in/out), busy options (busy-on-busy) when policy allows, emergency calling and location.
Gap items: docs/parity/gaps-calls-meetings.md §19 (1 item), §20 (2 items: call queues on the Calls page, busy options), §22 (2 items: PSTN caller ID/multi-line/private line, delegation/queues/emergency); §7 (2 items: multiple held calls; delegate consult transfer and Lock/Unlock).
Built so far: Personal tab only (desktop/qml/CallsView.qml:312), Manage delegates settings (desktop/qml/SettingsView.qml:4637), forwarding/unanswered/call groups (SettingsView.qml:4152), park (TASK-0186, TASK-0354), DND priority access (SettingsView.qml:2225), dial-out (TASK-0354, connected call pending KYC).

Also (docs/parity/calls.md §8, §14; spec §1.8 L330, §5 L565): up to 3 held calls on desktop with a held-call bar and Resume; Transfer during a delegate's consult (CallTransferDuringConsult); Lock Call / Unlock Call for shared line appearance. Built: call waiting holds one call while a second is answered (TASK-0502, desktop/src/call_waiting.rs).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A delegate sees delegator tabs and can place and answer calls on behalf of the delegator as Teams, checked with two test accounts
- [ ] #2 Multi-line / private line users see their line tabs and caller ID choice as Teams
- [ ] #3 Settings › Calls shows Call queues for a queue agent and opt-in/out saves where Teams saves it
- [ ] #4 Busy options show and save when the calling policy allows it
- [ ] #5 Emergency location shows and is sent with calls as Teams
- [ ] #6 Up to three calls can be held at once, each in Teams' held-call bar with Resume
- [ ] #7 A delegate consult can be transferred (CallTransferDuringConsult), and Lock Call / Unlock Call work on a shared-line call, as Teams
- [ ] #8 Tests cover the policy and settings reads; live comparison with Teams desktop where licences allow
- [ ] #9 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the call queue (agent opt-in) setting and its notifications; the "Choose a call to merge" dialog: merging works only inside a consult (src/calling/ubar.rs:882), so a held call and an active one can't be merged; the More call options menu's delegate items and Audio call ‹mobile›/‹work› (Conversation.qml:2056)
- [ ] #10 The More menu's Lock / Unlock and Merge (outside a consult) and Settings ▸ Privacy mode and Data work as Teams
<!-- AC:END -->
