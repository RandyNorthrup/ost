---
id: TASK-1368
title: The recap window shows only the pills that fit, the rest under "+N"
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T01:00:00Z'
updated_date: '2026-12-28T01:12:00Z'
labels:
  - desktop
  - bug
  - qml
  - i18n
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a meeting's recap window the right-hand card always shows four pills (Notes, AI summary, Custom summary, and Transcript or Mentions) and puts the fifth under "+1" (RecapWindow.qml, `right.shown`). The card is 500 wide whatever the window's size. The four fit in English, but words are longer in most languages, and then the pills run under "+1" and out of the card.

Measured offscreen on 2026-12-28 with the 62 languages of Teams' build 26304, at a window width of 1283 and 1920 (the same numbers): with the app's own font (OST Sans) a pill is cut off in 40 languages, and in 19 of them one shows less than 12 px or nothing. In German Mentions is gone and Custom summary is cut by a quarter. In Polish Custom summary and Mentions are gone, and "+1" doesn't list Custom summary, so the mouse can't reach it. Transcript and Mentions change places when one is picked under "+1", so these two can be reached. The left-hand card's pills (Speakers, Topics, Chapters) fit in all 62 languages.

Teams' code (build 26334, the recap's pills) uses Fluent's overflow list for both groups: it shows as many pills as fit, and a "+N" button with a menu of the others. The button is there only when something is left over. The picked pill has priority 2 and the others 1, so the picked one is always among those shown.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In each of the 62 languages every pill of the right-hand card is either shown whole or listed in the menu of "+N", which has the right number; nothing lies under the button or outside the card
- [x] #2 The picked pill is always one of those shown, also after it was picked in the menu
- [x] #3 "+N" is there only when a pill is left over; in English it still says "+1" with Transcript or Mentions in it, as before
- [x] #4 By keyboard the pills shown and "+N" are one Tab stop as before, and no hidden pill takes the focus
- [x] #5 A test with long and short words fails on the code before and passes on Qt 6.10.2 and 6.11.2
- [x] #6 A screen reader hears Teams' words for "+N" (show 2 more items), in the app language
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read how Teams picks the pills that show (Fluent's overflow list).
2. The same rule as a function of its own with a Node test (pill_fit.mjs); the window makes all five pills once, in a fixed order, and shows those the function names.
3. The keyboard goes on to the chosen pill when its pill is hidden; "+N" gets Teams' name.
4. A QML test with words of many lengths, red on the code before; then all 62 languages, locally.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Measured with the app's own font (OST Sans, loaded in the test). A first count with the system's font had said 51 languages instead of 40.

- #1: a local test gave the window's pills the words of each of the 62 languages of build 26304 and picked each pill once: 310 states, each with every pill whole or in the menu, "+N" with the right number and nothing under it. 1 to 5 pills show (1 in Polish with AI summary chosen). The badge "New" holds its word in all 62 (at most 53 px, French). Teams' translations stay out of the repository, so this test does too; tst_recap_window_pills.qml does the same with words of invented lengths.
- #2: the same tests; test_pick_one_in_the_menu picks in the menu.
- #3: test_five_pills_in_their_order: English says "+1" whichever is chosen, with Transcript in it, or Mentions when Transcript is chosen. test_words_of_any_length(short) and test_a_wide_card: all five and no button.
- #4: tst_recap_window_keys.qml, and test_no_hidden_pill_keeps_the_keyboard.
- #5: all 12 cases of tst_recap_window_pills.qml fail on the code before.
- #6: Teams' id meetingRecap:k2zswgr1_mf; it exists in all 62 languages.
- A bug found on the way and fixed: with no recording and Copilot turned off by the organization an empty pill stood among the others (test_without_copilot).
- The left-hand card (Speakers, Topics, Chapters) keeps its fixed three: they need 311 px at most, and the card is never narrower than 320.
- Not looked at in the running app.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The recap window shows as many of its right-hand pills as fit, the chosen one always, and lists the others under "+N", as Teams does. Before, pills were cut off in 40 of 62 languages.
<!-- SECTION:FINAL_SUMMARY:END -->
