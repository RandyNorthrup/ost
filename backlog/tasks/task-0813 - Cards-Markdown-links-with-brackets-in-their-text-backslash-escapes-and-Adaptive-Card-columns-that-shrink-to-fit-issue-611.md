---
id: TASK-0813
title: >-
  Cards: Markdown links with brackets in their text, backslash escapes, and
  Adaptive Card columns that shrink to fit (issue #611)
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-15T04:13:00Z'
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
- [ ] #1 In Adaptive and connector cards a Markdown link whose text has balanced brackets ([sample[bot]](url)) is one link with that text, as Teams
- [ ] #2 Backslash escapes of ASCII punctuation show the character alone (\_ as _, \[ as [), as Teams
- [ ] #3 An Adaptive Card ColumnSet never runs past the card: auto and stretch columns shrink as Teams flex layout does; a wrapping TextBlock wraps in it and one without wrap ends in an ellipsis
- [ ] #4 A synthetic GitHub-style review card renders inside its border in a harness test, and is compared side by side with Teams desktop on testpc2
<!-- AC:END -->
