---
id: TASK-1303
title: Shift+Enter in the compose box starts a new paragraph as in Teams
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-27T14:48:00Z'
labels:
  - compose
  - rich-text
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Shift+Enter in OST's box puts a line break into the same paragraph (Qt's line separator, sent as <br>). Teams' editor runs its Enter command for it, so there it starts a new paragraph (sent as a <p> of its own).

OST, read on linuxlt 2026-12-27 (OST Test 3, box in a dry run, nothing sent): two Shift+Return at the end of a quote gave one character each, still the same quoted paragraph, not an empty one. A plain rich TextEdit does the same: U+2028 for Shift+Return, a new paragraph for Return.

Teams desktop 26334, read in its editor's code, not measured live yet:
- in general Shift+Enter runs the editor's Enter command;
- in a list item and in a code block it is a line break in the same item or block;
- in a quote there are two handlers of the same priority, one for each way, so the code alone doesn't say which one wins.

What follows from it in OST: whatever goes by the paragraph (a heading, a quote, a list, "- " or "1. " typed at the start of a line) takes the lines before and after a Shift+Enter as one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams desktop is measured with the formatting bar closed and open: what Shift+Enter once and twice gives in a plain paragraph, after a heading, in a list item, in a code block, in a table cell and in a quote (the sent HTML read back, and where the cursor is), and how a blank line inside a quote is typed and sent
- [ ] #2 OST's box does the same in each of these places, in a new message, a reply, an edit and a channel post
- [ ] #3 A message with line breaks from before, or from another client, keeps them when it is shown and edited
- [ ] #4 Tests press the real key in each place and compare the sent HTML with Teams', each with a red drill
<!-- AC:END -->
