---
id: TASK-0682
title: Settings card icons and skin tone swatches as Teams
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-11T23:57:00Z'
updated_date: '2026-12-28T09:41:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-25 clean-up): branch parked/task-0682-card-icons in ~/coding/ost (12-11, 82 lines): nine Fluent 20 px regular icons added and matched to Teams' cards by path data (SettingsView.qml), the skin tone swatches as six SVGs in Teams' colours; live 12-12 on testpc1 the Appearance, Chats, General, Notifications, Accessibility and Calls icons and the swatches matched Teams; Recognition's icons left to TASK-0677. Missing: a rebase on main (SettingsView.qml 42 commits since), the icons in Dark and High contrast (#1 says every theme), and the side-by-side record (#3). Start from the branch.

Task state (2026-12-26, calendar agent): no criterion is met on main. The work in the note above is only on the local branch parked/task-0682-card-icons: not rebased, not in a PR, none of it on origin/main. So nothing is ticked and the status stays To Do until that branch is taken up again. What's missing is listed in the note above.

2026-12-26 (calendar agent): the branch is now on the fork as parked/task-0682-card-icons at 95cd26f1aef309286576f8c6c7728d2c957df3df, exactly as it was, not rebased. It stays parked: the work is real and what's missing is in the notes above.

2026-12-28 (calendar agent): the parked branch is taken up again, on main of the day, in one pull request with the Files and links page. The icons and swatches as in the note above; the nine icons that are new here are release 1.1.347's files byte for byte (fluent-sources.tsv, notices). desktop/tests/settings_card_icons.test.mjs: every card's icon is there, 24 cards have Teams' icons, six different swatches. Open: #1 and #3, the side by side with Teams in Light, Dark and High contrast (slot on testpc2, 2026-12-30); #2 is ticked then too.

Built so far (#1237, on main since 2026-12-28): every card's icon and the six swatches in Teams' colours. Open: the side by side with Teams in Light, Dark and High contrast (#3, and with it #1 and #2; slot on testpc2, 2026-12-30). The branch parked/task-0682-card-icons named above is gone; its work is in #1237.
<!-- SECTION:NOTES:END -->
