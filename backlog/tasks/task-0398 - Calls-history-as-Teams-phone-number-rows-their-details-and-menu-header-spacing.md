---
id: TASK-0398
title: >-
  Calls history as Teams: phone-number rows, their details and menu, header
  spacing
status: In Progress
assignee:
  - '@t398'
created_date: '2026-11-30T05:43:00Z'
updated_date: '2026-11-30T06:25:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope D), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditD.md, under its D-number, with screenshots and text dumps in audit/shots-D/ (t-* Teams, o-* OST).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 D-01: Calls history: phone-number calls show the formatted number, the "External unfamiliar" badge and Teams' person avatar (Details: number, External badge, only Call enabled, no quick message) instead of "Unknown user", as Teams desktop does it, checked side by side
- [ ] #2 D-02: Calls history: a phone-number row's ··· menu is Call back, Remove from view, Add to speed dial, Add contact, Block, Report call (no Chat), as Teams desktop does it, checked side by side
- [ ] #3 D-03: Calls app header: the "Calls" title 16 px right of its icon, and the History toggle's filled triangle, as Teams desktop does it, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research (done in bundles 26304): history row menu jt() = Call back, Chat (canChat), Remove from view, speed dial, Add contact, Block/Unblock (isPstn), Report call; Block posts the blocklist (userSettings/blocklist/manage {add}); a PSTN person is trust UNFAMILIAR/PSTN ("External unfamiliar" PersonWarning16Filled after the name; Details badge "External" on NeutralForeground3, 24 tall, radius 4); header emblem 28 px, title padding; History toggle CaretDown/Right12Filled.
2. Engine: call log rows name a 4: peer by its formatted number (libphonenumber-style display, as the dial pad shows it) and mark it pstn; unit tests.
3. QML CallsView: phone rows (number, trust glyph, Teams' picture for the number), Call button and Call back dial the number, menu without Chat and with Block/Unblock from the blocklist, Details (number, External badge, only Call enabled, no quick message), header spacing and caret.
4. Harness --calls-pstn-test (rows, menu, Details, block/unblock round trip) and spec docs/spec/calls-history.md.
5. Live side by side with Teams (ost-test1) on a test PC; PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: TASK-0355 built the history rows, Details pane, row menus and filters for Teams users and group calls; TASK-0354 places the phone call itself (its connected PSTN call waits on ost-test1's phone number) and shows "+1 805-697-1662" in the call window. Nothing names a 4: (phone) peer in CallsView.qml (names(), faces(), the Details pane and the row menu), so phone rows fall back to "Unknown user".
<!-- SECTION:NOTES:END -->
