---
id: TASK-1437
title: Editing a message keeps its headings, code blocks, inline code and lines
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-31T17:01:00Z'
labels:
  - compose
  - rich-text
  - messages
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When you edit one of your own messages in OST and choose Done, the message goes back without its headings and code blocks, even if you changed nothing. The words stay; the formatting is lost. Every 0.6 release does this, from v0.6.0 on, and so does main.

What an edit does today:
- a heading (1 to 3) becomes a normal paragraph, also in a table cell;
- a code block becomes normal paragraphs, one for each line: the block and its language are gone, the indentation stays;
- inline code becomes normal text;
- a horizontal line becomes an empty line;
- in v0.6.14 the inner list of a nested list comes out as a list of its own (main keeps it nested).
Bold, italic, underline, strikethrough, colours, sizes, links and quotes stay.

Way round until it is fixed: edit such a message in Teams.

Why: the edit box loads the message as Qt's own HTML (ComposeBox.setMessage). Theme.messageHtml, made for showing messages, turns <h1> into <p class="h1"> on the way, and Qt's import gives the box no code block, inline code or line of its own kind, so the box's export (richtext.cpp) writes them as paragraphs. A draft is loaded another way (RichText.importHtml) that knows all of them.

How it is known: the load and export of richtext.cpp, compiled on their own from v0.6.0, v0.6.14 and main and run on such messages, 2026-12-31; the other formats only on v0.6.14 and main. Not shown yet: the same in the whole running app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Editing a message and choosing Done without a change gives back the same formatting for: headings 1 to 3 (also in a table cell), a code block with its language, lines and indentation, inline code, a horizontal line and a nested list; in a chat, a channel post and a reply
- [ ] #2 What an edit keeps today still comes back the same: pictures, GIFs, stickers, emoji, mentions, a shared contact's card, links, quotes, tables, empty lines, attached files and a recorded clip, each alone and all in one message
- [ ] #3 Teams is measured: whether Done with nothing changed sends an edit at all; OST does the same
- [ ] #4 Tests load each of these, change nothing and compare the export with the message; each is red without the fix
- [ ] #5 Seen live: a test account edits its own message with a heading and a code block in OST, and Teams shows both afterwards
<!-- AC:END -->
