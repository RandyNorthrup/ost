---
id: TASK-0430
title: 'Compose: @ keeps suggesting past two spaces as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T22:26:00Z'
updated_date: '2026-12-02T04:19:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0428 (2026-12-01, Teams desktop 26304 on winpc, OST Test Team > OST test channel). Teams still suggests OST test channel 2 for "@OST test channel 2" (three spaces). OST's @ stops suggesting after two spaces (ComposeBox.checkMention: at most 40 characters and two spaces), so that query shows nothing. Find the rule Teams 26304 uses for when an @ query ends (its words, length and spaces) and follow it.

Built so far: the @ query rule from the first @mentions work (39540cdb): ends at a line break, after 40 characters or a third space.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Typing a team, channel, tag or person name with three or more words after @ suggests it as Teams does, checked side by side
- [x] #2 The @ query ends where Teams' ends it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's @ query rule from its bundles (AtMentionsExtension, compose Autocomplete, ECS defaults).
2. Check it on winpc in my own pop-out of OST test channel, typing key by key over CDP (nothing sent).
3. ComposeBox.checkMention: follow the rule (word-start @ with punctuation, last 4 words to open, no limit while open, add-people mode closing).
4. Harness --mention-query-test logs OST's steps for the same queries; compare side by side.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams' rule, from its 26304 bundles (270952 AtMentionsExtension, async-entry Autocomplete, config-prod):
  - Opening: AutocompleteInputProcessor passes the last prevWordLookup words (4 for Mentions) to _findExecutableRange. That takes the nearest word matching atMentionRegex `(?:^|\s)[-([{<>}\])"'\/\\*+=|~_:=.,^]*@`.
  - While the picker is open, updateItems follows the wrapped text with no limit on words or length.
  - Add-people mode (_dismissAutocompleteOnCriteria) goes off when both are true:
    - "@" plus the query is over maxAddPeopleSearchQueryLength (12) characters, or splits into more than maxAddPeopleSearchQuerySpacesNumber (2) parts;
    - only the fixed rows are left (everyone, nearby, addABot, addPeople, shareContact).
  - After that, _shouldHideAutoComplete closes the picker whenever only those rows match.
  - The roosterjs PickerPlugin (4 words, no length limit) belongs to another editor, not the compose box.
- Checked on winpc in my own pop-out of OST test channel, typing key by key over CDP (nothing sent):
  - "@OST test channel 2" lists OST test channel 2 and Share. "…2 x" stays open with only Share; "…xy" closes it.
  - "@" + 12 z stays open (Share only); the 13th z closes it.
  - "@zz zz " stays open; "@zz zz z" closes it.
  - Backspacing from "…2 xy": still closed at "…2 x", open again at "…2 " (the @ is back within 4 words).
  - Escape closes the picker; the next key opens it again.
  - "(@OST" opens it. "a@O" inside an open query doesn't start a new one.
- Fix: ComposeBox.checkMention follows that rule; mentionOff stands for add-people mode being off. The 40-character and two-space limits are gone.

- Side by side (this branch's harness build on testpc1 WSL, OST Test 3, --mention-query-test, with OST_QML_DIR for the last QML change). The same queries were typed key by key in Teams on winpc and in OST:
  - The first run closed one key early in three places. checkMention runs twice per key (text change, then cursor move), so add-people mode took effect on the same key. Now it takes effect from the next key (mentionOffValue).
  - Rerun: open or closed after every key matched Teams for "@OST test channel 2 xy" (open through "…2 x", closed at "xy"), "@" + 14 z (closed from the 13th z), "@zz zz zz" (closed from "@zz zz z") and "x (@OST a@O" (opens at "(@", still open at "a@O").
  - Row counts differ a little ("@O": Teams 11, OST 10), which comes from the people list and is outside this task.
- --word-mention-test --post: "@OST test channel 2" (three spaces) found and picked OST test channel 2. The post reached Teams with that mention, and the run deleted it.

- Codex review on #148: while the channel roster's answer was still on its way, only the fixed rows showed, so a long query turned add-people mode off and the next key closed the picker even when the person existed. Now only an answer for the current query can turn the mode off, and the roster's or directory's answer re-evaluates the picker (showMentionRows), opening it again when the answer has a match (718a45ad).

- After the fix, --mention-query-test on testpc1 (718a45ad's harness build) gave the same open/closed sequence as Teams for all four queries, with no QML errors.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's @ picker now starts, follows and ends the query by Teams 26304's own rule. "@OST test channel 2" (three spaces) suggests the channel, as in Teams.

**Teams' rule** (read from its bundles, then checked key by key in Teams on winpc; nothing was sent):
- The picker opens for an "@" at the start of a word, including after punctuation such as "(". The "@" must be within the last 4 words before the caret (the Mentions extension's `prevWordLookup: 4`).
- While open, the picker follows the typing with no limit on words or length.
- Add-people mode goes off once both hold:
  - "@" plus the query is over 12 characters (`maxAddPeopleSearchQueryLength`), or splits into more than 2 parts at spaces (`maxAddPeopleSearchQuerySpacesNumber`);
  - only the fixed rows match (Everyone, Add agent, Add someone, Share).
- After that, the picker closes from the next key on whenever only those rows match.

**Cause.** OST's `checkMention` ended the query after 40 characters or a third space. It also needed a space or the line start right before the "@".

**Changes**
- `ComposeBox.checkMention` follows Teams' rule above. `mentionOff` and `mentionOffValue` hold the add-people state.
- New harness `--mention-query-test` types Teams' measured queries key by key and logs open or closed after each key.
- `--word-mention-test` now picks the channel with the three-space query, and a person.
- Spec §19 updated with the rule and the measurements.

**Checked side by side** (testpc1 OST vs Teams on winpc): whether the picker was open or closed after each key matched Teams for "@OST test channel 2 xy", "@" + 14 z, "@zz zz zz" and "x (@OST a@O". A live post picked OST test channel 2 from the three-space query.

**Left over:** the status editor's own @ query (TitleBar) wasn't changed. Row counts differ slightly from Teams' people results.
<!-- SECTION:FINAL_SUMMARY:END -->
