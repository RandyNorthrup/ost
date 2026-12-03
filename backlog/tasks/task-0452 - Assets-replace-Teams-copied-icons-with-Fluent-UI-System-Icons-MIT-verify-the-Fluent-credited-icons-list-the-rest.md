---
id: TASK-0452
title: >-
  Assets: replace Teams-copied icons with Fluent UI System Icons (MIT), verify
  the Fluent-credited icons, list the rest
status: In Progress
assignee:
  - '@claude-fluent-icons'
created_date: '2026-12-03T00:55:00Z'
updated_date: '2026-12-03T01:35:00Z'
labels:
  - legal
  - assets
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0438 (PR #150), which flagged assets copied from Microsoft's Teams client or CDN with no open-source licence. Randy's decision: replace each Teams-copied icon with the matching Fluent UI System Icons glyph (MIT) where the same glyph exists in the same style and size; keep the original and list it (with a screenshot comparison) where none matches. Sounds stay unchanged. Illustrations, dialog pictures, stickers and captured data stay unchanged and are listed with where they are used and whether an MIT/CC0 equivalent exists. The ~970 icons/*.svg credited to Fluent UI get their origin checked one by one against a pinned Fluent UI release.

Built so far: desktop/assets/NOTICE.md lists the Microsoft-copied assets per row (TASK-0438); desktop/third_party_notices.py folds NOTICE.md and icons/LICENSE into desktop/THIRD-PARTY-NOTICES.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every icons/*.svg credited to Fluent UI is checked against a pinned Fluent UI System Icons version; the ones that are not Fluent's are identified
- [ ] #2 Every Teams-copied icon with a matching Fluent glyph (same glyph, style and size) is replaced by the Fluent SVG; file names and QML references keep working
- [ ] #3 Icons with no matching Fluent glyph are kept and listed with a before/after or Teams comparison screenshot
- [ ] #4 The Fluent SVGs used are vendored with their MIT licence and the recorded version and commit
- [ ] #5 NOTICE.md and the generated third-party notices record each asset's real source, and the CI notices check passes
- [ ] #6 Changed icons are rendered in OST at their real sizes, before and after, on a test PC
- [ ] #7 Illustrations, dialog pictures, stickers and captured data are listed (what, where used, MIT/CC0 equivalent or not) without changing them; sounds unchanged
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Pin Fluent UI System Icons 1.1.347 (tag commit 6c2c9075); fetch its SVG assets and the npm build
2. Compare every icons/*.svg with it: byte match, then a raster match in OST's frame (and bbox-aligned for a changed viewBox), at OST's real size
3. Icons that only match an earlier release: check releases 1.1.135-1.1.330 (npm builds, then the tagged repo files)
4. Record each icon's upstream file in icons/fluent-sources.tsv; desktop/fluent_icons.py checks coverage and rebuilds/verifies from upstream; write the upstream SVGs
5. NOTICE.md rows: drop replaced icons, add the non-Fluent ones found, Northstar row; notices generator lists every icon's source
6. Before/after gallery of every changed icon through OST's FluentIcon at real size (harness build, testpc1 WSL); comparison sheet for kept icons
7. List illustrations, dialog pictures, stickers and captured data with use and MIT/CC0 equivalents
8. PR, CI, Codex
<!-- SECTION:PLAN:END -->
