---
id: TASK-0435
title: 'Compose: a picked person goes out as one mention in Teams'' read-only wrapper'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-02T00:30:00Z'
updated_date: '2026-12-02T02:22:00Z'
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
- [ ] #1 A picked person's words post as one mention in Teams' read-only wrapper, byte for byte as Teams 26304 sends it
- [ ] #2 Editing such a message sends the same mention again
- [ ] #3 Status notes with a mention still send Teams' note format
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
