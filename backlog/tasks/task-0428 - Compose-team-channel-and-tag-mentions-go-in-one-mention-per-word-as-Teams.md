---
id: TASK-0428
title: 'Compose: team, channel and tag mentions go in one mention per word as Teams'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-01T20:44:00Z'
updated_date: '2026-12-01T21:55:00Z'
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
- [ ] #1 Picking a team, channel or tag in @ inserts one mention per word as Teams
- [ ] #2 The posted HTML and mentions match what Teams posts for them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read what Teams 26304 puts in its editor and posts for a picked team, channel, tag and General (a post in OST test channel, captured over CDP, then deleted).
2. ComposeBox.insertMention: one link per word for team/channel/tag, each marked with its pick.
3. teams_html_with_media: a pick's words go out as one mention in Teams' read-only wrapper (team, channel, tag); itemid as a string; edit form gives the words back per word.
4. Unit tests from the captured post; harness --word-mention-test; live post from OST checked in Teams, then deleted.
<!-- SECTION:PLAN:END -->
