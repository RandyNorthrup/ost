---
id: TASK-0877
title: >-
  Hover card: the hovered email row writes window alpha 0 (see-through on an
  ARGB window)
status: To Do
assignee: []
created_date: '2026-12-17T18:31:00Z'
labels:
  - overlap
  - translucency
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found 2026-12-17 18:22 UTC by test-infra's WSLg GPU comparison on testpc2 (testinfra/wsl/gpu-tp2/d3d12/overlap-gpu-fix-*-window.png). With the real pointer resting over the people hover card's email row (HoverCard.qml hcFill2: a 312.7 x 32 Rectangle whose colour is th.menuHover while hovered, else transparent; the mail glyph, the address Text and the Copy button hcFill3 on it), the window grab (grabWindow, alpha kept) had ~6,000-9,000 pixels at alpha 0 exactly in that row's box (413,438)-(726,470), while the rest of the opaque card was 255. Opened by the harness with the pointer elsewhere, the same card is 255 everywhere under both llvmpipe and d3d12. OST's window has an alpha channel on Wayland where Qt keeps client-side decorations (TASK-0860/#702), so alpha 0 there can show what's behind the window through the card: Randy's original see-through concern. Not yet known: whether llvmpipe does the same in the hovered state, and which item writes the alpha (the row's Rectangle, the Text, the FluentIcon, or something drawn with blending off / a premultiplied or transparent colour / a layer).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A harness command hovers a given window point (a synthetic pointer move, so HoverHandlers see it), and the hovered email row is reproduced under llvmpipe and d3d12 on testpc2 and natively on linuxlt, its window alpha measured
- [ ] #2 The item that writes alpha below 255 is found (children hidden one by one in the harness) and the cause explained
- [ ] #3 Whether it shows through on a real desktop is checked on a compositor where Qt keeps client decorations and an ARGB window (labwc in client mode), with a screenshot over a coloured background
- [ ] #4 Fixed: no hovered row in the hover card (or any card or menu with the same pattern) writes window alpha below 255 over its opaque background; a test fails without the fix
- [ ] #5 The translucency sweep grabs the hover card with its rows hovered (the harness hover), so the window-alpha scan keeps covering it
<!-- AC:END -->
