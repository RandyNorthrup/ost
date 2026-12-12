---
id: TASK-0727
title: >-
  OST Sans: a renamed Selawik with Semibold advances matched to Segoe UI (OFL
  derivative)
status: To Do
assignee: []
created_date: '2026-12-12T02:21:00Z'
labels:
  - desktop
  - fonts
  - licensing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0724, which measured OST's Selawik against Segoe UI as Teams desktop 26334 lays it out, over 1,200 of the app's strings. Regular and Bold match to 0.1 %. Selawik Semibold runs 1.6-1.9 % wide: a 2.25-2.7 px mean gap per string at 12-16 px, up to 14 px on long strings. The coordinator approved fixing it once, at the font, as a renamed derivative.

The work:
- Build "OST Sans" from the upstream Selawik files, pinned by hash, with a reproducible fontTools step under tools/fonts.
  - All five files get the new family name. "Selawik" is a Reserved Font Name under the OFL, so it mustn't appear in the names.
  - The name table's copyright, licence and description follow the OFL: the original copyright notices kept, ours added for the modification.
  - In the Semibold file, the advance widths are scaled by 1/1.0165; the outlines stay untouched. Every other file keeps its upstream advances byte for byte.
- Ship the OFL text and a FONTLOG (what changed, how it's built).
- Update the licence inventory (BUNDLED-LIBRARIES or its equivalent), the SBOM component and the REUSE/SPDX data for the font files.
- Point Theme.font, Main.qml's FontLoaders and native.cpp at OST Sans. Segoe UI is still used where the machine has it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tools/fonts builds OST Sans reproducibly from upstream Selawik files pinned by SHA-256; all five files are named OST Sans, with the OFL copyright, licence and description fields and our modification notice
- [ ] #2 Semibold's advance widths are scaled by 1/1.0165 with the outlines untouched; a test checks the sampled strings' widths against Segoe UI's (from TASK-0724) and that the other files' advances are byte-identical to upstream
- [ ] #3 The OFL text and a FONTLOG ship with the fonts; the licence inventory, the SBOM component and the REUSE/SPDX data cover them
- [ ] #4 OST uses OST Sans where Segoe UI isn't installed; the AppImage's start-up is measured before and after and shows no cost
<!-- AC:END -->
