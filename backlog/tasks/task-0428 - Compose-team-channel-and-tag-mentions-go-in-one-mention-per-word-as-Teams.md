---
id: TASK-0428
title: 'Compose: team, channel and tag mentions go in one mention per word as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T20:44:00Z'
updated_date: '2026-12-02T00:42:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0422 (2026-12-01, Teams desktop 26304 on winpc, OST test channel). Teams' compose inserts a picked team, channel or tag as one mention per word, like a person: "OST Test Team" becomes OST, Test and Team, each <mention type="team"> with the team thread id; "OST test tag" and Team Owners become one <mention type="tag" mri="tmu3aacUko"|"owners"> per word, all inside one <readonly> wrapper. OST inserts one link for the whole name. What Teams posts for these (the readonly wrapper for tags) needs reading from a Teams post first.

Built so far: whole-name team, channel and tag mentions (TASK-0416, ComposeBox.insertMention).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Picking a team, channel or tag in @ inserts one mention per word as Teams
- [x] #2 The posted HTML and mentions match what Teams posts for them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read what Teams 26304 puts in its editor and posts for a picked team, channel, tag and General (a post in OST test channel, captured over CDP, then deleted).
2. ComposeBox.insertMention: one link per word for team/channel/tag, each marked with its pick.
3. teams_html_with_media: a pick's words go out as one mention in Teams' read-only wrapper (team, channel, tag); itemid as a string; edit form gives the words back per word.
4. Unit tests from the captured post; harness --word-mention-test; live post from OST checked in Teams, then deleted.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams desktop 26304 on winpc as ost-test1, 2026-12-01):
  - I made one post, "OST TEST 428 per-word mentions", in OST Test Team > OST test channel. It picks OST Test Team, OST test channel 2, OST test tag and General.
  - I read Teams' editor DOM and the POST body over CDP, read only. The post was then deleted (soft delete, so a tombstone remains).
  - Editor: each word is its own <mention type="team|channel|tag" mri=…>. A pick's words sit inside one <readonly class="skipProofing" itemtype="http://schema.skype.com/Mention" spellcheck="false">. Teams' edit box for the post shows them the same way.
  - Posted: one mention per pick, inside the read-only wrapper: <readonly …><span itemtype="http://schema.skype.com/Mention" itemscope itemid="0">OST Test Team</span></readonly>&nbsp;. The mentions entry has the whole name as displayName, and itemid is a string ("0").
  - Teams' IndexedDB copy drops the wrapper and turns itemid into a number. That is why older notes saw no wrapper for teams and channels.
- Fix:
  - ComposeBox.insertMention: one link per word, each mention-{kind}:{id}#{pick}.
  - teams_html_with_media:
    - a pick's consecutive words, with only spaces between, go out as one mention;
    - team, channel and tag mentions go in the read-only wrapper;
    - itemid is sent as a string.
  - mentions_as_tokens (the edit form): one link per word, each marked #e{n}.
- Unit tests:
  - editor_mentions_become_teams_mentions: the captured post byte for byte, a pick made twice in a row, a split pick, an old whole-name link.
  - tag_mentions_send_and_highlight_as_teams: the edit form per word, resent as one mention.
  - The edit round trip, with a multi-word channel.
  - shared_contacts_read_and_send_as_teams_does: string itemid.
  - Run on GitHub Actions: all 1322 lib tests on the first build, the mention tests after the last change.
- Live (testpc1 WSL, this branch's harness build, OST Test 3, --word-mention-test --post):
  - Picking OST Test Team, OST test tag and General put one link per word: OST|Test|Team with mention-team:19:ekCP…#mx59f2hc-1, OST|test|tag with mention-tag:tmu3aacUko#…, and General.
  - The post "OST TEST 428 OST per-word 142057" reached Teams on winpc with one mention each: OST Test Team (team), OST test tag (tag), General (channel). Teams' copy holds it the same way as Teams' own post.
  - The run deleted it (DELETED 1796163747744), and Teams shows it empty.
  - In that run, "@OST test channel 2" found nothing. OST's @ query stops after two spaces; Teams' doesn't. That is follow-up TASK-0430. The harness now picks the channel with "@test channel 2", and the unit tests cover a multi-word channel.
- Not verified:
  - Whether Teams also sends a person mention's itemid as a string. Its serializer is shared, but the test rules allowed no person mention.
  - What Backspace does inside a pick, compared with Teams.

- Codex review on #145: a bold or italic pick split into one mention per word, because the compose box exports the spaces between its words as <b>&nbsp;</b>. The pick grouping now accepts balanced inline formatting around those spaces (a0f97bbc), with a unit test.

- Person itemid (the coordinator's check, 2026-12-01):
  - I made one Teams post in OST Test Team > OST test channel, "OST TEST 428 person itemid", mentioning OST Test 3 from winpc's main window. The pop-outs other agents had open didn't render, so I used the main window.
  - I read the request over CDP, then deleted the post (soft delete).
  - Teams sent "itemid":"0", a string, for the person, as it does for teams, channels and tags. So a string itemid for every mention type is right.
  - docs/spec/messages-and-composer.md said a number, taken from an OST-sent message. The spec line is now corrected.
  - The same capture shows that Teams 26304 also wraps a person's words in the read-only wrapper and sends them as one mention ("OST Test 3"). OST still sends a person as one span per word. That is outside this task's criteria and touches status notes (presence::note_html), so it is follow-up TASK-0435.

- Codex review on #145 (second finding): a word with only part of it formatted comes in two adjacent runs with nothing between them, and the join put a space there ("O ST"). The join now adds a space only where the words had one (spaces_between), with a unit test.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Picking a team, channel or tag in @ now puts in one mention per word, as Teams 26304's editor does. The post goes out as Teams posts it.

**Research.** I made one Teams post in OST Test Team > OST test channel and read it over CDP, read only; it is now deleted.
- Teams' editor holds each word as its own mention, with a pick's words in one `<readonly class="skipProofing" …>` wrapper.
- Sent, each pick is **one** mention inside that wrapper: `<readonly …><span itemtype="http://schema.skype.com/Mention" itemscope itemid="0">OST Test Team</span></readonly>`. Its `mentions` entry has the whole name, and `itemid` is a string.
- Teams' edit box gives the words back one per word.

**Cause.** OST inserted one link for the whole name. Only tags got the read-only wrapper, and the itemid went out as a number.

**Changes**
- `ComposeBox.insertMention`: one link per word, each `mention-{kind}:{id}#{pick}`.
- `teams_html_with_media`:
  - a pick's consecutive words (spaces only between them) become one mention;
  - team, channel and tag mentions go in Teams' read-only wrapper;
  - `itemid` is serialized as a string.
- `mentions_as_tokens`: the edit form splits a team, channel or tag into one link per word (`#e{n}`), so an edit resends the same mention.
- Harness `--word-mention-test` (`--post`, `--keep=`).

**Checked**
- Unit tests: the captured Teams post byte for byte, plus the edit form and the round trip.
- Live on testpc1 (OST Test 3): one link per word. The post reached Teams on winpc with one mention per pick, and the run deleted it.

**Follow-up:** TASK-0430. OST's @ query stops after two spaces; Teams' doesn't.
<!-- SECTION:FINAL_SUMMARY:END -->
