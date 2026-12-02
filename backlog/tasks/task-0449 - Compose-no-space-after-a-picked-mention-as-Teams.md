---
id: TASK-0449
title: 'Compose: no space after a picked mention, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:31:00Z'
updated_date: '2026-12-02T12:46:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0446 (Teams 26304 on winpc as ost-test1, OST test channel reply box, 2026-12-02, nothing sent). Teams' editor puts nothing after a picked person, team, channel or tag except its seven word joiners: picking OST Test 3 and typing "y" gives "...<mention>3</mention></readonly>\u2060x7y", and a typed space becomes the only space ("...</readonly>\u2060x7&nbsp;"). OST adds a no-break space after each pick (ComposeBox.insertMention, team/channel/tag and person, and Everyone), so typing a space after a pick gives two.

Still to read before changing it: whether Teams adds a space when the message ends with a mention or on send (TASK-0428/0435 captures show "</readonly>&nbsp;end" with a typed space), and what its posts list shows; the teams_html_with_media tests that expect the trailing space.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Picking a person, team, channel, tag or Everyone leaves the caret right after the mention with no space, as Teams' editor does, checked side by side
- [x] #2 What OST sends for a message with a picked mention matches what Teams sends
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304 on winpc (own pop-outs of OST test channel and a group chat, CDP): the editor after a pick in the compose box, a reply box and the status note; the posted HTML for a message ending in a mention (one test post, deleted).
2. ComposeBox: a pick ends in a word joiner, not a no-break space (person, team, channel, tag, Everyone); Backspace takes the joiner with the last word (shared MentionQuery.mentionBackspace); the edit form gets a joiner after a line-ending mention.
3. Status note: the same pick, Backspace and Teams' count without joiners.
4. teams_html_with_media: a space typed right after a mention goes as &nbsp;, as Teams sends it.
5. Tests (Rust, node), a --mention-space-test harness, live check on testpc2 beside winpc.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on winpc (own pop-outs of OST test channel and OST TEST 408 handoff, CDP, 2026-12-02): picking OST Test 3, OST test tag, OST test channel 2 or Everyone leaves `⁠x7` after the mention and the caret after them, no space; a typed space is held as `&nbsp;`. The same in the channel compose box, a reply box and Set status message.
- Sent ("OST TEST 449 ends with" + OST Test 3 in OST test channel, posted then deleted): `<p>OST TEST 449 ends with <readonly …><span … itemid="0">OST Test 3</span></readonly></p>`. Its draft drops a trailing typed space (`…</readonly></p>`).
- Status note ("OST TEST 449 note" + OST Test 2 + " and x", published then cleared): `…OST Test 2</span>&nbsp;and x</p>`. Its count leaves the joiners out ("s OST Test 2" = 12 / 280).
- Backspace: the pick's last word takes the joiners with it ("r OST Test~", "r OST~", "r ").
- OST: picks end in one word joiner (ComposeBox.afterPick; status note pickMention), shared Backspace in MentionQuery.mentionBackspace (bot joiner kept), edit form adds a joiner after a line-ending mention, status-note count without joiners; teams_html_with_media sends a space right after a mention as &nbsp; once something follows it on the line.
- Live (testpc2 WSL, test3, --mention-space-test, nothing sent): person, OST test tag and Everyone ("OST Personal 1, +2") end in U+2060, " y" typed is plain text after it, Backspaces go "r OST Test~", "r OST~", "r ", "r"; status note "s OST Test 1" counts 12 / 280, same Backspaces.
- Tests: messages a_pick_ends_without_a_space_as_teams_sends_it, presence notes_with_mentions_are_teams_bodies (now Teams' &nbsp;and), node mention_query Backspace test.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Picks no longer add a space after a mention, as in Teams.

Teams 26304's editor puts only word joiners after a picked person, team, channel, tag or Everyone and leaves the caret right after the mention, so a typed space is the only one. OST added a no-break space, so typing a space gave two.

Changes:
- ComposeBox: every pick ends in one word joiner (`afterPick`). Typing after it is plain text, and the joiner is not sent. Backspace on a pick's last word takes the joiner too (a bot's joiner stays, TASK-0445). The edit form adds a joiner after a mention that ends a line.
- Status note: the same pick and Backspace; the count leaves joiners out, as Teams' does.
- MentionQuery.mentionBackspace: the shared Backspace rule, tested in node.
- teams_html_with_media: a space typed right after a mention goes as `&nbsp;` once something follows it on the line, as Teams sends it (messages and status notes). A message ending in a mention is sent as `…</readonly></p>`, byte for byte as Teams' capture.
- --mention-space-test harness; spec updated.

Tests: Rust a_pick_ends_without_a_space_as_teams_sends_it and the updated notes test; node mention_query Backspace test; live check on testpc2 against Teams on winpc.
<!-- SECTION:FINAL_SUMMARY:END -->
