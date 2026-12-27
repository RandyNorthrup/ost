---
id: TASK-1005
title: 'OneDrive: a click on a search suggestion also opens the For you card under it'
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-22T17:07:00Z'
updated_date: '2026-12-27T01:31:00Z'
labels:
  - desktop
  - onedrive
  - search
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the 0.6.2 live checks (2026-12-22, release build 0.6.2 dry run, testpc1 WSLg, profile signed in as ost-test2).

In OneDrive view the top search box's suggestion dropdown lies over the "For you" cards. A click on a suggestion that sits over a card also reaches the card: the card under the pointer opened ("Team budget", Excel) instead of only the suggestion.

Steps to repeat:
1. Sign in and open OneDrive from the app bar, so the For you cards fill the area under the search box.
2. Click the top search box and type a word with file matches (for example "budget" or "Weekly team sync").
3. Wait for the suggestion dropdown; it covers the For you cards.
4. Click a suggestion right over a card.

Expected (Teams): only the clicked suggestion opens. Seen: the card under it opened.

Not yet checked: whether 0.6.1 does the same (the coordinator: a real annoyance if it does).

Not part of this: opening a .loop or .mp4 file result from search outside OST. Teams desktop does the same (checked as ost-test1 on testpc1, 2026-12-22: both a .loop and a recording .mp4 result opened in the browser), and docs/spec/file-actions.md says other files always open in the browser. On WSLg xdg-open has no Linux browser, so Windows shows "Pick an app".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A click on a search suggestion over the OneDrive view opens only that suggestion; nothing under the dropdown gets the click (mouse press and release, touch, and Enter on a highlighted suggestion)
- [x] #2 The same holds wherever the search dropdown lies over clickable content (Home, chat list, a chat) - checked on each
- [x] #3 0.6.1 checked for the same fault and the result noted here
- [x] #4 A harness test reproduces the click-through before the fix and passes after it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built on task-1005-suggest-clicks: SearchSuggest.qml has one background that keeps clicks, right-clicks, hover and the wheel from what lies under the dropdown, and each row and button takes its own press. Written with Gemini Neon, reviewed and completed here.

Evidence (Claude cloud machine, Qt 6.10.2, 2026-12-27, at 908029691):
- #1 and #2: tst_search_suggest_click_through.qml, 11 tests green: click, tap, right-click, hover and wheel over OneDrive's For you cards and Home, the chat list and a chat, and Enter on a picked suggestion. Right-click, hover and wheel are each tried with the dropdown closed too, where they reach what is there. All 171 QML test files green, QML lint clean.
- #3: 0.6.1 has the same fault: its SearchSuggest.qml fails 6 of the 8 tests of the first version of that file, the same 6 as main's.
- #4: with main's SearchSuggest.qml 9 of the 11 are red. Without the background 5 are red; without its hover or its wheel only that test; with the left button only, the two right-click checks; without the action buttons' own press, only the controls test.

Left: the live comparison with Teams, and a real touch screen (the taps are Qt Test's).
<!-- SECTION:NOTES:END -->
