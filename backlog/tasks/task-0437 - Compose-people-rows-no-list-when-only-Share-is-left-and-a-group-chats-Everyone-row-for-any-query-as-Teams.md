---
id: TASK-0437
title: >-
  Compose: @ people rows: no list when only Share is left, and a group chat's
  Everyone row for any query, as Teams
status: To Do
assignee: []
created_date: '2026-12-02T04:21:00Z'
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
- [ ] #1 Where Teams shows no list for a query that leaves only Share, OST shows none either, checked side by side in a chat and a channel
- [ ] #2 A group chat's Everyone row shows for the queries Teams shows it for
<!-- AC:END -->
