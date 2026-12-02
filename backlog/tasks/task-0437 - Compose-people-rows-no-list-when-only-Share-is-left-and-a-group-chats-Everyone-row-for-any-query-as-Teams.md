---
id: TASK-0437
title: >-
  Compose: @ people rows: no list when only Share is left, and a group chat's
  Everyone row for any query, as Teams
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-02T04:21:00Z'
updated_date: '2026-12-02T05:19:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's rule in its bundles (930187 getChatMentionResults/getChannelMentionResults, 270952 _shouldHideAutoComplete, the worker's static items) and measure it key by key in my own pop-outs on winpc.
2. ComposeBox: Everyone row for any query in group and meeting chats; keep the Share-only behaviour if Teams keeps it.
3. Move the @ query rule (word start, last 4 words, add-people limits) into a shared qml/mention_query.mjs with node tests; ComposeBox and the status-note editor both use it.
4. Status-note editor: Teams' rule for that editor (same AtMentionsExtension, add-people mode off).
5. Side-by-side checks against Teams on winpc, PR, CI, Codex.
<!-- SECTION:PLAN:END -->
