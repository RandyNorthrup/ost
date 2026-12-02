---
id: TASK-0435
title: 'Compose: a picked person goes out as one mention in Teams'' read-only wrapper'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T00:30:00Z'
updated_date: '2026-12-02T04:01:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0428 (2026-12-01, Teams desktop 26304 on winpc as ost-test1, OST Test Team > OST test channel, post "OST TEST 428 person itemid", read over CDP and then deleted).

What Teams 26304 does:
- Its editor puts a picked person's words (OST, Test, 3) in one <readonly class="skipProofing" itemtype="http://schema.skype.com/Mention" spellcheck="false"> wrapper, the same as for a team, channel or tag.
- It sends them as one mention inside that wrapper: <readonly …><span itemtype="http://schema.skype.com/Mention" itemscope itemid="0">OST Test 3</span></readonly>&nbsp;, with one mentions entry ("itemid":"0", "displayName":"OST Test 3").
- Its edit box shows the words one per word again.

What OST does: it still sends one span per word, without the wrapper ("Randy", "Northrup" as itemid 0 and 1).

Built so far:
- TASK-0428 groups a pick's words into one mention for teams, channels and tags (`mention-{kind}:{id}#{pick}` links; teams_html_with_media).
- The itemid is already sent as a string for every mention.
- Status notes (api::presence::note_html) join a person's per-word spans themselves. A change here must keep their format, which is captured in presence.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A picked person's words post as one mention in Teams' read-only wrapper, byte for byte as Teams 26304 sends it
- [x] #2 Editing such a message sends the same mention again
- [x] #3 Status notes with a mention still send Teams' note format
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find every consumer of the per-person mention format: ComposeBox.insertMention, teams_html_with_media, mentions_as_tokens (edit form), presence::note_html (status notes, TitleBar's status editor).
2. ComposeBox: a picked person's words carry their pick (mention:{mri}#{pick}); bots keep theirs.
3. teams_html_with_media: a person pick goes out as one mention in Teams' read-only wrapper (itemscope bare, string itemid); links without a pick stay one span each.
4. Edit form: a wrapped person comes back one link per word (#e{n}); older per-word spans are left as they were.
5. note_html: reads the wrapped form as the plain span, so notes keep Teams' note format.
6. Unit tests (send, edit round trip, notes); harness --word-mention-test picks a person; live post from OST checked in Teams on winpc, then deleted.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams 26304 on winpc as ost-test1, in my own pop-out of OST Test Team > OST test channel, 2026-12-01):
  - Teams' editor holds a picked person as one <mention type="person"> per word, inside one <readonly class="skipProofing" …> wrapper.
  - I posted "OST TEST 435 person capture" with OST Test 3 picked, and read the POST from Teams' worker over CDP: <p>OST TEST 435 person capture <readonly class="skipProofing" itemtype="http://schema.skype.com/Mention" spellcheck="false"><span itemtype="http://schema.skype.com/Mention" itemscope itemid="0">OST Test 3</span></readonly>&nbsp;end</p>. Its mentions were [{"@type":…,"itemid":"0","mri":"8:orgid:01c4860d-…","mentionType":"person","displayName":"OST Test 3"}].
  - I deleted that post from Teams (soft delete). I also deleted an earlier post whose request wasn't captured.
- Where the per-person format is used:
  - ComposeBox.insertMention;
  - teams_html_with_media;
  - mentions_as_tokens (the edit form);
  - presence::note_html (status notes). TitleBar's status editor puts one mention:{mri} link per word, without a pick.
- Fix:
  - ComposeBox.insertMention: each word's link for a person carries the pick (mention:{mri}#{pick}). Bots (28:) and whole-name mentions are unchanged.
  - teams_html_with_media: a person pick goes out as one mention in the wrapper, as for teams, channels and tags. A link without a pick is still one span (itemscope="").
  - mentions_as_tokens: a person's single span comes back as one link per word (#e{n}).
    - An older message's per-word spans (the same person with only spaces between) stay as plain links, so an edit sends them as they were.
  - note_html: reads the wrapped span as the plain one. A note stays in Teams' note format however its words are linked.
- Unit tests:
  - person_picks_go_out_as_one_mention_in_teams_wrapper: the capture byte for byte, plus the same person picked twice in a row, a bold pick, a person next to a channel, links without a pick, and a bot.
  - resent_messages_show_once: the edit round trip of the wrapped form. The old per-word form is unchanged.
  - notes_with_mentions_are_teams_bodies: words with a pick, and two people.

- Live (this branch's harness build on testpc1 WSL, OST Test 3, --word-mention-test --post --word-person="OST Test 1"):
  - The editor had OST|Test|1, each word linked as mention:8:orgid:4287e791-…#mx5iya1u-5, next to the team, channel, tag and General picks.
  - The post "OST TEST 428 OST per-word 184519" came back with one mention span "OST Test 1".
  - In Teams on winpc (ost-test1, my pop-out) it rendered as one mention (itemid 4) in the mention-you orange, with the @ badge, next to the team, channel, tag and General mentions.
  - The run deleted it (DELETED 1796179594537), and Teams shows it deleted.
- Status notes and edits weren't checked live; the unit tests cover them. TitleBar's status editor wasn't changed: its links have no pick, so note_html gets the same input as before.

- Self-review after opening #148: the edit form treated the same person picked twice in a row (two whole-name spans) as the older per-word form. Now only single-word spans of one person, side by side, count as that form (8bfb884b). A unit test covers it (resent_messages_show_once). CI passed on 8bfb884b.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A person picked in @ now goes out the way Teams 26304 sends one: a single mention with the whole name, inside Teams' read-only wrapper.

**Research.** On winpc (ost-test1, my own pop-out of OST test channel), I posted "OST TEST 435 person capture" mentioning OST Test 3 and read the request from Teams' worker over CDP. The post is now deleted.
- Content: `<readonly class="skipProofing" itemtype="http://schema.skype.com/Mention" spellcheck="false"><span itemtype="http://schema.skype.com/Mention" itemscope itemid="0">OST Test 3</span></readonly>&nbsp;`.
- Mentions: one entry with `"itemid":"0"` and `displayName` "OST Test 3".

**Cause.** OST put one link per word with no pick marker, so each word went out as its own unwrapped span ("OST", "Test", "3").

**Changes**
- `ComposeBox.insertMention`: each word's link for a person carries the pick (`mention:{mri}#{pick}`). Bots keep their own mention.
- `teams_html_with_media`: a person pick is joined into one mention in the wrapper, as teams, channels and tags already were. A link without a pick (the status editor's, older drafts) is still one span.
- `mentions_as_tokens` (edit form): a person comes back one link per word (`#e{n}`), as in Teams' edit box, so an edit resends the same mention. An older message's per-word spans are edited and sent as they were.
- `presence::note_html`: reads the wrapped form as the plain span, so status notes keep Teams' note format (no wrapper, `data-itemprops`).
- Spec §19 updated with the person wire format and OST's handling.

**Checked**
- Unit tests:
  - the capture byte for byte;
  - the same person picked twice, a bold pick, a person next to a channel, links without a pick, and a bot;
  - the edit round trip for the new and old forms;
  - notes with picked words and two people.
- All 1326 lib tests passed on GitHub Actions.
- Live (testpc1, OST Test 3): a post mentioning OST Test 1 reached Teams on winpc as one mention ("mentions you", orange). The run then deleted it.

**Not checked live:** editing a message, and status notes. Unit tests cover both, and the status editor itself is unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
