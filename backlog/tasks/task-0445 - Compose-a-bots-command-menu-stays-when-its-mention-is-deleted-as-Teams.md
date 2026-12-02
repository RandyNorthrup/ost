---
id: TASK-0445
title: 'Compose: a bot''s command menu stays when its mention is deleted, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:15:00Z'
updated_date: '2026-12-02T09:52:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0427. Teams 26304 (winpc 2026-12-02, OST test channel reply box, Forms for Microsoft Teams picked): Backspace removes the bot mention one word at a time and the command menu stays open with both commands, even once the whole mention is gone. Typing still filters it ("H": Help), a space closes it for good, and picking a command then inserts " title " where the mention was ("He" then Help: "He Help&nbsp;"). With text before the mention ("x "), the menu also stays once the mention is gone, and the next Backspace (deleting the space) closes it. OST closes the menu as soon as the character before its anchor isn't the word joiner after the mention.

Built so far: the menu, its filter and the inserted command (TASK-0427).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Deleting the bot mention keeps its command menu open, filtering and inserting as before, as Teams does
- [x] #2 Deleting past where the mention was closes the menu, as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' editor and menu while the bot mention is deleted, with and without text before it (winpc reply box, CDP; nothing sent).
2. Count the menu's query from the word joiner after the mention, which stays when the mention goes.
3. Check with a harness against Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on winpc (ost-test1, my pop-out's Reply in thread box, CDP, nothing sent), Forms for Microsoft Teams picked: each Backspace removes a word of the mention (Teams, Microsoft, for, Forms); the menu keeps both commands throughout and after the mention is gone; more Backspaces then change nothing and the menu stays; "H" leaves Help; Help picked gives "He\u2060 Help&nbsp;"; a space closes it. With "x " before the mention: the menu stays once the mention is gone ("x&nbsp;" left), and the next Backspace leaves "x" and closes it.
- OST closed the menu as soon as the character before its saved position wasn't the word joiner after the mention. ComposeBox.checkMention now counts the query from the nearest word joiner before the caret, as long as as many joiners come before the caret as when the bot was picked (so deleting the mention keeps it; deleting the joiner, or moving the caret before it, ends it). Backspace there (TASK-0446) keeps the joiner while removing the mention's words, does nothing with nothing before it while the menu is open, and otherwise removes the character before it with it.
- Live (testpc1, OST Test 3, --mention-edit-test, nothing sent): BOTBS: the menu keeps both commands after each of 4 Backspaces (Teams, Microsoft, for, Forms) and two more; "H" leaves Help; Help gives U+2060HU+0020HelpU+00A0. BOTBSX ("x " first): open after the mention is gone ("x U+2060"), closed after the next Backspace ("x"). Same as Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A bot's command menu now stays open when its mention is deleted, as in Teams 26304, and closes once you delete past where the mention was.

- ComposeBox.checkMention: the menu's query is what follows the word joiner after the bot's mention (the nearest one before the caret, while the number of joiners before the caret is what it was at the pick). The joiner stays when the mention's words are removed.
- With TASK-0446's Backspace, removing the mention keeps the joiner; Backspace with nothing before it does nothing while the menu is open; with text before it, it removes that character and the joiner, closing the menu.
- Checked live on testpc1 with --mention-edit-test (nothing sent), step by step against Teams' editor on winpc.
<!-- SECTION:FINAL_SUMMARY:END -->
