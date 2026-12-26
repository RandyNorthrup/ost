---
id: TASK-0877
title: >-
  Hover card: the hovered email row writes window alpha 0 (see-through on an
  ARGB window)
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-17T18:31:00Z'
updated_date: '2026-12-25T22:30:00Z'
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
- [x] #1 A harness command hovers a given window point (a synthetic pointer move, so HoverHandlers see it), and the hovered email row is reproduced under llvmpipe and d3d12 on testpc2 and natively on linuxlt, its window alpha measured
- [x] #2 The item that writes alpha below 255 is found (children hidden one by one in the harness) and the cause explained
- [x] #3 Whether it shows through on a real desktop is checked on a compositor where Qt keeps client decorations and an ARGB window (labwc in client mode), with a screenshot over a coloured background
- [x] #4 Fixed: no hovered row in the hover card (or any card or menu with the same pattern) writes window alpha below 255 over its opaque background; a test fails without the fix
- [x] #5 The translucency sweep grabs the hover card with its rows hovered (the harness hover), so the window-alpha scan keeps covering it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-18 (test-infra): cause found. Not WSLg, not d3d12, and not a path users take: the overlap harness itself. Its scan read `border` on every Rectangle it walked (overlap_check.mjs isRectLike and the outline check). Reading QML's `border` makes the rectangle's QQuickPen, and from then on Qt Quick draws it as an opaque (0,0,0,0) box (black, or alpha 0 in an ARGB window) whenever its colour goes fully transparent: QTBUG-137166 (6.9.0), also QTBUG-143661, -148569, -152494 (6.12). Evidence: in OST, with no earlier scans the hovered row going transparent is clean; one JS read of row.border.width turns it black (7,473 px on linuxlt iris). The renderer's debug output shows the row's node staying in the opaque batch (11 opaque nodes before and after). Standalone reproducer testinfra/hover/repro/min.qml (15 lines): REPRODUCED on Qt 6.10.2 (linuxlt sway, iris) and 6.11.2 (laptop headless sway), clean with QSG_NO_DEPTH_BUFFER=1 and on the offscreen platform. A half-transparent colour blends correctly; only alpha 0 fails. On screen (WSLg, Windows screenshot) it is a solid black bar. labwc client mode: OST's window is ARGB there (alphaBufferSize 8); nothing showed through in normal hovering. #1: hoverAt / overlap-hover / overlap-hovercard (PR #735), reproduced on testpc1 (WSLg, llvmpipe and d3d12) and linuxlt. #5: the sweep grabs the hovered fixture card and, in full mode, the chat title's (PR #735). #4 reframed: the fix is in the harness (PR #735 commit 736d4895a: no direct `.border` reads; WindowTool.rectBorder reads an existing pen without making one; unit test fails on the old code), plus desktop/tests/border_reads.test.mjs guarding production JS reads of `.border` (all current ones checked: test-only, or a border the item sets itself). PR #734 (hover-card fills) closed as unneeded.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The hover card's email row turning into a black bar (window alpha 0 in an ARGB window) came from our own overlap harness, not a path users take. The scan read `border` on every Rectangle. Reading QML's `border` creates the rectangle's QQuickPen, and from then on Qt Quick draws it as an opaque (0,0,0,0) box whenever its colour goes fully transparent while the depth buffer is in use. This is QTBUG-137166 (and its duplicates), reproduced with a 15-line QML file on Qt 6.10.2, 6.11.2 and 6.12.1.

Shipped:
- #735 (merged): the overlap scan no longer reads `border`; WindowTool.rectBorder reads an existing pen without creating one. desktop/tests/border_reads.test.mjs lists every JS read of `<item>.border` in OST's QML, and a new one fails until checked. The harness gained hoverAt / overlap-hover / overlap-hovercard (a made-up card, no account), and the sweep grabs the hovered card.
- #757 (merged 2026-12-19 04:02 UTC): OST runs Qt Quick without its depth buffer (QSG_NO_DEPTH_BUFFER=1 unless the user set it; an empty value keeps Qt's depth buffer). Measured cost: none on linuxlt's Intel GPU, on llvmpipe (about 7% less CPU) or in a two-stream call.
- #734 (the hover-card fills) closed as unneeded once the cause was known.

Tests: overlap_check.test.mjs (the scan reads no border when given a reader; fails on the old code), border_reads.test.mjs, main.rs no_depth_buffer_tests. Live on linuxlt: scans, then hover and un-hover, leave the row clean (the old build gave 7,473 black px).

Upstream: a comment for QTBUG-137166 (versions, min.qml, the QSG_NO_DEPTH_BUFFER workaround) is drafted in testinfra/hover/qt-bug-report-draft.md, waiting for Randy's sign-in to bugreports.qt.io.
<!-- SECTION:FINAL_SUMMARY:END -->
