---
id: TASK-0687
title: >-
  Search box as Teams: centered on the window, pills that fit plus Expand
  filters, You in People, Send feedback footer
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T00:00:00Z'
updated_date: '2026-12-12T04:44:00Z'
labels:
  - parity
  - desktop
  - search
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams: the box is 417 x 32 at x 307.5 at rest and 468 wide at x 256.5 while focused or holding a query, centred on the window (centre 490 at 984). The empty-focus popup (468 wide) shows the scope pills that fit (Messages, Files, Channels, Group chats, Meetings) and an 'Expand filters' chevron (28 px at its end); People includes you ('OST Test 1 (You)'); the footer is 'Send feedback' (12 px #616161) with thumbs up/down. Typed: from:<person>, Messages, Files, Channels pills that fit, then the chevron.
OST: the box is 468 wide at x 138 (centre 372), all six pills with no chevron, People without you, and a 'Tip: Go right to a chat or channel (Ctrl+G)' footer.
Note: the title bar itself is TASK-0632's; coordinate the box position with that task's owner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The search box is positioned and sized as Teams at rest, focused and with a query
- [ ] #2 The suggestion pills show the ones that fit and an Expand filters chevron that shows the rest, as Teams
- [ ] #3 People in the empty-focus popup include you as Teams; the footer is Teams' Send feedback with the thumbs
- [ ] #4 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 at a real 984 window (testpc1 2026-12-12 03:10): the box is at 138 (468 wide) with Back 68 and Forward 100 at rest, focused, typing and on the results page, as OST already has; the audit's 256.5 was a measuring artefact (an emulated viewport).
- Empty focus: the pills that fit and a 28 px "Expand filters" chevron at the band's end (36 in); expanded, the rest wrap under them and the chevron is "Collapse filters". Footer: Send feedback with the thumbs, no Tip row. People include "OST Test 1 (You)".

- People with nothing typed: Teams shows the top-N list's directory people only (no guests, rooms or groups), so ost-test1 gets OST Test 2, OST Test 3, Randy Northrup, OST Test 1 (You) (you are the mailbox's own contact, ranked 10th, 4th once the others are left out). OST showed the guest ost-personal2-0238 second and so never reached you: search::zero_state_suggest_people filters them (the new-chat picker keeps its own list).

- Correction (same day): the box's place depends on the app. Teams' captures at a real 984 window show Back at 186.5 and the box centred at 256.5 in Settings, the Store and results opened from Settings, but Back at 68 and the box at 138 in Chat (and results opened from Chat). The rule is in Teams' title bar code; to be read over CDP before changing OST.

- Correction: Teams 26304 shows "OST Test 1 (You)" second (OST Test 2, You, OST Test 3, Randy Northrup), so leaving guests, rooms and groups out of the top-N list isn't Teams' rule. That change is reverted. The box's zero-state request gets read over CDP on 26334 (testpc2) before People is changed.
<!-- SECTION:NOTES:END -->
