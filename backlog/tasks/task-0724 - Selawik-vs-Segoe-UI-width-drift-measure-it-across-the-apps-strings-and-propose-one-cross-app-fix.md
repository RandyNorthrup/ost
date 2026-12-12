---
id: TASK-0724
title: >-
  Selawik vs Segoe UI width drift: measure it across the app's strings and
  propose one cross-app fix
status: To Do
assignee: []
created_date: '2026-12-12T02:14:00Z'
labels:
  - parity
  - desktop
  - fonts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Where Segoe UI isn't installed (Linux, macOS), OST draws its UI in Microsoft's open Selawik. Theme.font picks Segoe UI when the system has it, else Selawik; the files are in desktop/assets/fonts. Selawik was made to stand in for Segoe UI, but the gold-polish audit (TASK-0702, Teams desktop 26334 on testpc2) measured it 1-4 % narrower for the header's tab labels: 205.3 px of labels in Teams against 200.6 in OST. So even with Teams' exact insets, the later tabs drift left by up to 3 px, and "Add a tab" by 5. The same drift touches every text-driven layout in the app: tab rows, pills, menus, wrapped text, centred labels. So it should be settled once, not patched per component.

Questions:
1. How large is the gap? Compare OST's Selawik as Qt lays it out (TextMetrics / FontMetrics in OST's own Qt, as OST renders it) with Segoe UI as Teams desktop lays it out (WebView2 canvas measureText over CDP, Teams' own font stack). Use a realistic sample: the app's own UI strings from desktop/qml (qsTr literals), at 12, 14 and 16 px, regular and semibold. Report the ratio per size and weight, its spread, and the worst strings.
2. Options, each with its residual error:
   - A per-size and per-weight letterSpacing (or a font stretch factor) in Theme's font definitions, so that Selawik's run widths match Segoe UI's on average.
   - Selawik's own variants (Semilight, Semibold, Light, Bold), and whether Qt's hinting or subpixel positioning (hintingPreference, PreferNoHinting) changes the widths.
   - Freely licensed fonts that match Segoe UI's advance widths more closely. Segoe UI itself can't be shipped.
3. For each option, the effect on legibility (glyph shapes and spacing at 12-16 px, compared side by side) and on memory (the extra font files or variants loaded).

The outcome is a proposal to the coordinator before anything changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Selawik/Segoe UI width ratio is measured over the app's own UI strings at 12, 14 and 16 px, regular and semibold (OST's Qt layout against Teams desktop's measureText over CDP), with its spread and worst cases
- [ ] #2 Each option (letterSpacing or stretch per size and weight, Selawik variants and hinting, freely licensed metric-closer fonts) is measured for residual error, legibility and memory
- [ ] #3 A proposal goes to the coordinator before any change; the chosen fix, if any, is its own follow-up
<!-- AC:END -->
