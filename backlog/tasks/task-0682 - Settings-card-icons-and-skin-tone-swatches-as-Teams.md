---
id: TASK-0682
title: Settings card icons and skin tone swatches as Teams
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-11T23:57:00Z'
updated_date: '2026-12-12T03:35:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams uses different card icons on Chats and channels (Compose: pencil; Read receipts; In post channels, show recent activity; Suggested replies), Privacy (Do not disturb) and Appearance (Skin tone preference: hand), and its six skin tone swatches are the emoji tone colours (yellow, then the five Fluent emoji skin tones).
OST shows a keyboard, an eye, sort arrows, a sparkle chat, a filled DND circle and an emoji face, and lighter flat swatches.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each Settings card shows Teams' icon (regular, 20 px) in every theme
- [ ] #2 The skin tone swatches use Teams' colours
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304's card SVGs over CDP (probes 2 and 3) matched against @fluentui/svg-icons 1.1.348 by path similarity.
2. Change the cards whose icon differs (0.9 or above); add the missing Fluent icons; Teams' skin tone swatches (radial gradients).
3. Live check side by side; qmllint.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Matched by difflib ratio of the whole path data (0.9+), not a prefix: a first prefix match had wrongly given Sound speaker_settings (Devices' Audio settings icon); Sound stays speaker_2 (0.99).
- Live 2026-12-12 (OST as test3 on testpc1, build ea75fb5): Appearance, Chats, General, Notifications, Accessibility and Calls icons match Teams' captures; the skin tone swatches match.
- Recognition's icons move to TASK-0677 (which redoes those cards).
<!-- SECTION:NOTES:END -->
