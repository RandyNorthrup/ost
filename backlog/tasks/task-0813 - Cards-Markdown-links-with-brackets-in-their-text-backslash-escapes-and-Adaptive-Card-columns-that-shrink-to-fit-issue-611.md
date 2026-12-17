---
id: TASK-0813
title: >-
  Cards: Markdown links with brackets in their text, backslash escapes, and
  Adaptive Card columns that shrink to fit (issue #611)
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-15T04:13:00Z'
updated_date: '2026-12-15T04:20:00Z'
labels:
  - parity
  - desktop
  - cards
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Contributor issue #611 (pbjorklund): GitHub review cards showed `[sample[bot]](url)` as raw Markdown with stray backslashes, and their long author and title lines ran past the card's border.

On main, both card renderers (AdaptiveCard.qml's markdown(), ConnectorCard.qml's inline()) find links with `\[([^\]]+)\]\(...\)`, so link text with brackets in it, such as a GitHub app's `sample[bot]`, stays raw Markdown, and neither reads Markdown's backslash escapes (`\_`, `\[`, `\*`), which show as typed. An Adaptive Card ColumnSet's auto column takes its content's natural width with no limit, so a long line in one pushes past the card's edge; Adaptive Cards (Teams) lay columns out as flex items, an auto column `flex: 0 1 auto` and a stretch one `1 1 50px`, both with `min-width: 0`, so they shrink to fit and the text wraps or ends in an ellipsis. A TextBlock without wrap draws as rich text, which Qt can't elide, so it runs on instead of ending in "...".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In Adaptive and connector cards a Markdown link whose text has balanced brackets ([sample[bot]](url)) is one link with that text, as Teams
- [x] #2 Backslash escapes of ASCII punctuation show the character alone (\_ as _, \[ as [), as Teams
- [x] #3 An Adaptive Card ColumnSet never runs past the card: auto and stretch columns shrink as Teams flex layout does; a wrapping TextBlock wraps in it and one without wrap ends in an ellipsis
- [ ] #4 A synthetic GitHub-style review card renders inside its border in a harness test, and is compared side by side with Teams desktop on testpc2
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One module for card Markdown links (balanced brackets), backslash escapes and ColumnSet widths (flex shrink), with node tests.
2. AdaptiveCard.qml and ConnectorCard.qml use it; a TextBlock that may be cut is styled text so it ends in an ellipsis.
3. A QML unit test with a synthetic GitHub-style review card in both renderers (red on main, green after).
4. Live: the same cards sent as properties.cards in the test2/test3 1:1, Teams desktop 26334 and OST side by side on testpc2.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-15): desktop/qml/card_markdown.mjs (protectEscapes/restoreEscapes, replaceLinks, plainText, columnWidths) used by AdaptiveCard.qml (markdown(), naturalWidth, ColumnSet widths; TextBlocks without wrap or with maxLines as StyledText with ElideRight) and ConnectorCard.qml (inline()). Tests: desktop/tests/card_markdown.test.mjs (8) and desktop/tests/tst_card_markdown.qml. On main the QML test fails all three ways the issue reports: raw [sample[bot]](...), visible backslashes, the author line ending at 679 in a 448 card; with the change it passes. Left: AC #4, the side-by-side with Teams desktop (booked 2026-12-15 13:30 UTC slot).
<!-- SECTION:NOTES:END -->
