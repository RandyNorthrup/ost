---
id: TASK-0437
title: >-
  Compose: @ people rows: no list when only Share is left, and a group chat's
  Everyone row for any query, as Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T04:21:00Z'
updated_date: '2026-12-02T06:23:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the TASK-0426/0427 bot-mentions agent (#149) on Teams 26304, 2026-12-01, and left for this follow-up:
- Teams shows no list at all when Share someone's contact info would be the only row (for example "@d" in a group chat).
- Teams shows a group chat's Everyone row for any query.

Note: in OST Test Team > OST test channel, Teams 26304 kept the list open with only Share for "@zz" and "@zzz…" (TASK-0430's key-by-key check on winpc). So the Share-only rule may depend on where the box is (chat or channel), or on the people provider. Read the rule from Teams' bundles (AtMentionsExtension, _shouldHideAutoComplete, the worker's base items) before changing it.

Built so far:
- ComposeBox's picker (mentionPicker.people) offers Everyone only when "everyone" starts with the query.
- TASK-0430's add-people mode closes the picker when only the fixed rows match after "@" and the query pass 12 characters or 2 space-separated parts. Before that, a Share-only list stays open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Where Teams shows no list for a query that leaves only Share, OST shows none either, checked side by side in a chat and a channel
- [x] #2 A group chat's Everyone row shows for the queries Teams shows it for
- [x] #3 The status-note editor starts, follows and closes its @ list by Teams' rule for that editor (the compose box's query rule without add-people mode; closed when nobody matches or when dismissed), checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's rule in its bundles (930187 getChatMentionResults/getChannelMentionResults, 270952 _shouldHideAutoComplete, the worker's static items) and measure it key by key in my own pop-outs on winpc.
2. ComposeBox: Everyone row for any query in group and meeting chats; keep the Share-only behaviour if Teams keeps it.
3. Move the @ query rule (word start, last 4 words, add-people limits) into a shared qml/mention_query.mjs with node tests; ComposeBox and the status-note editor both use it.
4. Status-note editor: Teams' rule for that editor (same AtMentionsExtension, add-people mode off).
5. Side-by-side checks against Teams on winpc, PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304's rule, from its bundles:
  - Chats (930187 getChatMentionResults `so`): Everyone is added after the people and bots whenever the chat may @Everyone (`uo`: not 1:1, members within the limit), without matching the query. Share is added whenever the query holds "@" (`ao`), unless the chat has a Teams personal (consumer) or SMS member (`co`), which also drops Add agent.
  - Channels (getChannelMentionResults): Share is always added (`It`).
  - 270952 `_shouldHideAutoComplete` hides a list of only fixed rows (Everyone, Nearby, Add agent, Add someone, Share) only when add-people mode is off (TASK-0430's rule); `_updateResultSubject` and the Autocomplete close the list only when it is empty. So before add-people mode goes off a Share-only list stays open.
  - The worker's unified provider (getStaticItems) builds the same static rows, but it runs only with enableUnifiedAtMentionsCDLQuery, which config-prod doesn't set.
- Measured in Teams desktop on winpc, typing key by key over CDP in my own pop-outs (nothing sent; all closed afterwards):
  - 1:1 chat with OST Test 2: "@d", "@z", "@zz" list only Share and stay open.
  - OST test channel and OST layout test: "@d", "@zz", "@q", "@ev" list only Share and stay open.
  - Meeting chat "OST TEST 400 meet now": "@d", "@zz", "@ever", "@x y" all list Everyone, Add someone, Share.
  - Group chat "OST Personal 2, +2" (has a personal account): "@d", "@zz" list Everyone and Add someone (no Share, no Add agent).
  - So the "@d shows no list" seen in TASK-0426 doesn't happen in Teams desktop 26304; OST already kept Share-only lists open, as Teams does.
- Fix: ComposeBox offers a group chat's Everyone row for any query (it needed "everyone" to start with the query). The Share-only rule is written down in ComposeBox and spec §19.
- --mention-query-test now takes --mention-query-in=<chat id or name>, --mention-queries=<q>|<q> and --mention-query-rows.
- Side by side, OST (this branch's harness build, OST Test 3, testpc1 WSL, QML from the branch via OST_QML_DIR):
  - OST test channel: "@d", "@zz", "@q", "@ev" open with only Share, as Teams.
  - 1:1 chat with ost-test1: "@d", "@zz" open with only Share, as Teams.
  - Group chat "OST Personal 2, +2": Everyone for "@d", "@z", "@zz", "@o", "@x", "@x y", as Teams.
- Status-note editor (second commit):
  - Teams' editor (async-entry, `status_note_editor_placeholder`) is its compose editor with the same AtMentionsExtension (`Yh`: isAddPeopleModeAtMentionsEnabled false), and its composeFeatureFlags set no maxAddPeopleSearchQueryLength or SpacesNumber. So the query rule is the compose box's (word-start "@" within the last 4 words, followed while open) without add-people mode; the list closes when the people search answers with nobody (`_renderItems` on an empty answer) and the next key asks again.
  - Measured on winpc: "@ost test 3" lists OST Test 2, OST Test 3, OST Test Room; "…3 x" closes it; "@zzzzzzzzzzzzzz" is closed from "@z"; "a b c d @os" opens.
  - It's the same rule as ComposeBox's, so it now lives in qml/mention_query.mjs (`find`, `pastAddPeopleLimit`, node tests in desktop/tests/mention_query.test.mjs); ComposeBox.checkMention and the status editor both use it. The editor's list shows only while people match (it showed an empty list before), and the 40-character rule is gone.
  - OST side (--note-query-test, testpc1): "@ost test 3" lists OST Test 3, "…3 x" closes; "@zzzzzzzzzzzzzz" closed throughout; "a b c d @os" and "a b c d e @os" open; "x@os" never opens.
  - Results differ (not the rule): Teams answers "@" alone with the top-N people and searches from one character; OST from two. A follow-up task covers them.
- Left over: in a chat with a personal or SMS member Teams drops Share and Add agent; OST still shows both. In a 1:1 chat Teams lists Copilot and Add agent for "@" alone; OST doesn't.

- Codex review on #151: a search answer still on its way reopened the status list after Escape or a press outside. Now a dismissal with people in the list ends that query (mentionAt -1), and an answer reopens it only while the note page is up. The next key looks again, as in Teams. --note-query-test takes "~" after a key to dismiss right then. On testpc1, "@ost t~" stayed closed when its answer came, and "…e" opened it again.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's @ picker now lists a group chat's Everyone row for any query, and keeps a list of only Share open, as Teams 26304 does. The status-note editor uses Teams' @ query rule, shared with the compose box.

**Teams' rule** (read from its bundles, then typed key by key in my own pop-outs on winpc; nothing sent):
- getChatMentionResults adds Everyone without matching the query, so "@d", "@zz" and "@x y" list it in group and meeting chats.
- The chat and channel providers always add Share, and only add-people mode (TASK-0430) hides a list of fixed rows. "@d" and "@zz" stay open with only Share in a 1:1 chat and in channels. The "no list" seen in TASK-0426 doesn't happen in Teams desktop.
- The status-note editor is Teams' compose editor with the same mentions extension and add-people mode off. The query rule is the same (word-start "@" within the last 4 words, followed while open), with no length limit. The list closes when the search finds nobody.

**Changes**
- ComposeBox: the Everyone row no longer needs "everyone" to start with the query.
- New `qml/mention_query.mjs` holds the query rule (`find`, `pastAddPeopleLimit`), with node tests. ComposeBox.checkMention and the status-note editor both use it. The status list shows only while people match, and its old 40-character rule is gone.
- Harness: `--mention-query-test` takes `--mention-query-in`, `--mention-queries` and `--mention-query-rows`. New `--note-query-test` covers the status note.
- Spec: messages-and-composer.md §19 and presence.md updated.

**Checked side by side** (OST Test 3 on testpc1 against Teams on winpc):
- OST test channel and a 1:1 chat: "@d" and "@zz" stay open with only Share.
- Group chat: Everyone shows for every query.
- Status note: "@ost test 3" lists OST Test 3, and "…3 x" closes the list. "@zzz…" stays closed. "a b c d @os" opens.

**Left over**
- The status note's results (a follow-up task): Teams lists the top people for "@" alone and searches from 1 character.
- In chats with a personal or SMS member, Teams drops Share and Add agent; OST still shows both.
<!-- SECTION:FINAL_SUMMARY:END -->
