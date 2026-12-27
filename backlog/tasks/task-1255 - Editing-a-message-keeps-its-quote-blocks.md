---
id: TASK-1255
title: Editing a message keeps its quote blocks
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-27T02:51:00Z'
updated_date: '2026-12-27T02:51:00Z'
labels:
  - compose
  - rich-text
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Every way that puts a sent message's HTML into the box through Qt's HTML import (editing a sent or a scheduled message, a draft taken from another device, a message given back to its box in Qt's form) drops its quote blocks, so the message goes out with the quoted lines as plain paragraphs although nobody touched them.

Measured in cloud run d338ebae7 (2026-12-27; the message's edit HTML, the box's import as an edit does it, the box's export, the send's teams_html_with_media), the same on main d11041c60 and in v0.6.8 434348c87:
- <p>before</p><blockquote><p>quoted line</p></blockquote> goes out as <p>before</p><p>quoted line</p>;
- <blockquote> with bold, italic and a link in it: they stay, the quote goes;
- <blockquote><p>q1</p><p>q2</p></blockquote><p>then text</p> goes out as three plain paragraphs;
- a reply's quote is not affected (it is kept apart from the box's text).

Qt's import keeps the quote on each block as its quote level (QTextFormat::BlockQuoteLevel; Qt's own Markdown writer gives "> quoted" after it); the box's export and its quote look go by the box's own quote mark only. A draft of this device keeps its quotes: the box's own importer puts it in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An edited message with a quote block goes out with it as Teams sends one (<blockquote>), whatever was changed elsewhere in the message, also over several edits in a row
- [ ] #2 A quote with formatting, links or mentions in it keeps them and stays a quote; a quote followed by text and text followed by a quote keep their order and kind
- [ ] #3 In the edit box the quote looks as a quote typed there does (Teams' quote), and one undo takes the edit's whole import back
- [ ] #4 A reply's quote is unchanged by this
- [ ] #5 Tests run each shape through the edit, the send and the draft three times, each with a red drill
- [ ] #6 Editing a scheduled message, and a draft from another device, keep their quote blocks the same way
<!-- AC:END -->
