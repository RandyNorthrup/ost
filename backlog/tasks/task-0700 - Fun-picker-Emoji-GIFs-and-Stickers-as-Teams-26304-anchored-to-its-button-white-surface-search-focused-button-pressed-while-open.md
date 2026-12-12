---
id: TASK-0700
title: >-
  Fun picker (Emoji, GIFs and Stickers) as Teams 26304: anchored to its button,
  white surface, search focused, button pressed while open
status: To Do
assignee: []
created_date: '2026-12-12T00:06:00Z'
labels:
  - parity
  - desktop
  - compose
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354) side by side at the same 1384 x 851 content size, light theme, chat "OST Test 3". Measured through Teams' WebView2 (CDP: getBoundingClientRect / computed style) and OST's own item tree.

Teams (compose box's Emoji, GIFs and Stickers button at (1136, 788), 32 x 32):
- The picker (data-tid sendMessageCommands-popup-UnifiedFunPicker-content, role dialog) is 318 x 487 at (850, 301): its right edge on the button's right edge (1168) and its bottom on the button's top (788).
- Surface: white (#FFFFFF, NeutralBackground1), radius 4.
- The search field (data-tid unified-picker-search-bar, placeholder "Find something fun") has the focus when the picker opens: white field, 1 px border, brand underline; the input is 256 x 30 at (867, 371).
- The button shows its pressed state while the picker is open (icon in brand, rgb(91, 95, 199)).
- Inside, OST already matches within about 1 px: the tabs (All, Emoji, GIFs, Stickers at 30 / 89 / 166 / 236 from the left, 50 tall), the section headings at 16, See all at 238, "GIFs powered by GIPHY".

OST today:
- The picker is 316 x 485 at (996, 288.7): its right edge on the compose box's right edge (1312), its bottom 8 over the box (773.7), so 146 px right of and 14 px above Teams'.
- Surface #FAFAFA.
- The search field is a grey filled field and doesn't take the focus.
- The Emoji button keeps its normal look while the picker is open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The picker opens with its right edge on its button's right edge and its bottom on the button's top, measured against Teams desktop at the same window size (compose box and a reply box)
- [ ] #2 The surface is NeutralBackground1 (white in Light) in every theme, as Teams' (Dark and High contrast checked too)
- [ ] #3 The search field takes the focus when the picker opens and is drawn as Teams' (white, 1 px border, brand underline when focused)
- [ ] #4 The Emoji button shows Teams' pressed state while its picker is open
- [ ] #5 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
