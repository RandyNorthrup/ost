---
id: TASK-0449
title: 'Compose: no space after a picked mention, as Teams'
status: To Do
assignee: []
created_date: '2026-12-02T09:31:00Z'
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
- [ ] #1 Picking a person, team, channel, tag or Everyone leaves the caret right after the mention with no space, as Teams' editor does, checked side by side
- [ ] #2 What OST sends for a message with a picked mention matches what Teams sends
<!-- AC:END -->
