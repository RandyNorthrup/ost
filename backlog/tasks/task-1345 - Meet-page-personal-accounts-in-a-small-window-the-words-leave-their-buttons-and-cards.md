---
id: TASK-1345
title: >-
  Meet page (personal accounts): in a small window the words leave their buttons
  and cards
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T19:56:00Z'
updated_date: '2026-12-27T20:22:00Z'
labels:
  - qml
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
MeetView.qml gives its left pane 400 px and shares the rest between two columns (`colW`, line 158), however narrow the window. The words in the buttons have no width of their own, so they run out of the button on both sides, over the button beside it.

Measured in a QML test with OST's own font (OST Sans), in English, on 2026-12-27. The page is as wide as the window without the app rail; OST's window can be made 800 px wide, which leaves about 732 px. "Icon and words" is the row in the button, 30 px more than the words:
- page 732: "Join with a meeting ID" and "Create a meeting link" have 104 px, their icon and words need 193 and 185. On a link's card "Join" and "Share link" have 24 px each and need 26 and 63. The card's "Created ..." and the explainer card's text run out of their cards too.
- page 832: the two buttons have 154 px, "Share link" 49.
- page 900: the two buttons have 188 px, so "Join with a meeting ID" is still 5 px too wide; "Share link" just fits.
- page 1000 and wider: all of it fits.

With a wider font (DejaVu Sans, as in CI's container) the icon of "Join with a meeting ID" lies outside its button at 900. That is how it was found: a test of TASK-1305 failed there.

Not known: what Teams for personal use does in a small window. The page was measured at full width only (2026-11-28, teams.live.com), and the Teams 26334 bundle at hand has no code of it. Not looked at: the page's Calls list, and other languages; the two buttons' words are neither in ids.json nor in untranslated.txt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams for personal use shows on this page in a window of 800, 900 and 1000 px is read on teams.live.com and written in the notes
- [ ] #2 From the smallest window on, every button, card and text of the Meet page stays inside its place, as Teams does it, also with a wider font
- [ ] #3 A QML test draws the page at 732 and 900 px and is red on the code before
- [ ] #4 At full width the page looks as before
- [ ] #5 "Join with a meeting ID" and "Create a meeting link" have a Teams string id in desktop/i18n/ids.json and appear in the app language
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Second fault, seen while measuring (2026-12-27): "Join with a meeting ID" and "Create a meeting link" stand neither in ids.json nor in untranslated.txt, so they stay English in every app language. Teams 26334.1703 has both texts in English (found by text with l10n.py's own matching: virtualConsumerEvents:k3chmure4 and virtualConsumerEvents:kaisuipd9, both used by the code of Teams' own Meet page and translated). So they need an id, not a line in untranslated.txt.

They are not the only ones: 28 texts of MeetView.qml stand in neither list; for 18 of them Teams 26334 has the English text, for 10 not (same count, same day).
<!-- SECTION:NOTES:END -->
