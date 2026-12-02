---
id: TASK-0446
title: 'Compose: Backspace after a picked mention removes its last word, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:15:00Z'
updated_date: '2026-12-02T10:10:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from TASK-0428/TASK-0435 (not compared then). Teams 26304 (winpc 2026-12-02, OST test channel reply box): with the caret right after a picked person, team, channel, tag or bot, each Backspace removes the mention's last whole word together with the space before it ("OST test channel 2" -> "OST test channel" -> "OST test" -> "OST" -> gone, the read-only wrapper with the last word). A typed space after the mention goes first, as ordinary text. OST deletes one character of the word, leaving a mention of part of a word ("OST Test Tea").

Built so far: one mention link per word, each carrying its pick (TASK-0428, TASK-0435).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Backspace right after a picked person, team, channel, tag or bot mention removes its last word and the space before it, as Teams does
- [x] #2 Other Backspaces are unchanged
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read what Backspace does after a picked person, team, channel, tag and bot in Teams' editor (winpc reply box, CDP; nothing sent).
2. ComposeBox: Backspace right after a mention link removes its last word and the space before it.
3. Check with a harness against Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on winpc (ost-test1, my pop-out's Reply in thread box, CDP, nothing sent): with the caret right after a picked mention, each Backspace removes its last whole word with the &nbsp; before it: OST Test 3 (3, Test, OST), OST Test Team (a typed space first, then Team, Test, OST), OST test channel 2 (2, channel, test, OST), OST test tag (tag, test, OST), Forms for Microsoft Teams. The last word takes the read-only wrapper with it. Teams adds no space after a pick (follow-up TASK-0449).
- OST deleted one letter, leaving a mention of part of a word (it would post "OST Test Tea"). ComposeBox.backspaceMention (from Keys.onPressed, no selection, no Ctrl/Alt): when the character before the caret, past any word joiners, is in a mention link (mention:, mention-team:, -channel:, -tag:, -bot:, -everyone:), it removes that word (the whole word if the caret is inside it) and the space before it when the word before that is the same link. Other Backspaces are untouched.
- Live (testpc1, OST Test 3, --mention-edit-test with real Backspace key presses, nothing sent): team, channel, tag and person (OST Test 1) go a word at a time after OST's own trailing space: e.g. "x OST test channel 2 " -> "x OST test channel 2" -> "x OST test channel" -> "x OST test" -> "x OST" -> "x " -> "x"; links stay whole words; a caret inside "Te|am" removes "Team" and its space. Same as Teams.

- Codex review on #155: with the caret right after a space inside one link (a name kept whole, as a suggested action's bot is inserted), Backspace took the word before and the word after. It now takes only the word before that space, with the space. Live on testpc1 (--mention-edit-test, MENTIONBS whole): "x Forms for |Microsoft Teams" -> "x Forms Microsoft Teams", still one link. The word joiner and no-break space in the code are now escapes.

- Codex review on #155 (second): with text right before a bot's leftover word joiner, Backspace removed one UTF-16 unit, splitting an emoji. Now it removes only the joiner and leaves the key to the box, which deletes the whole character before it. Live on testpc1 (BOTBSE): "x 😀\u2060" -> "x " in one Backspace; the harness logs code points.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Backspace right after a picked mention now removes its last whole word and the space before it, as in Teams 26304, so a person, team, channel, tag or bot goes a word at a time and never leaves part of a word as a mention.

- ComposeBox.backspaceMention (Keys.onPressed): finds the mention link before the caret (past a bot's word joiner) and removes that word; other Backspaces are unchanged.
- Checked live on testpc1 with --mention-edit-test (real key presses, nothing sent) for a team, channel, tag, person and bot, against Teams' editor on winpc.
- Follow-up TASK-0449: Teams puts no space after a picked mention; OST still does.
<!-- SECTION:FINAL_SUMMARY:END -->
